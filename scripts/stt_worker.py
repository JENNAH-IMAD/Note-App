"""Optional local speech engines. Only the setup command downloads weights."""
import argparse
import json
import os
import re
import sys
from pathlib import Path

ALIGNMENT_LANGUAGES = ("ar", "fr", "en")
MODELS = {
    "moulsot": ("atlasia/moulsot.v0.3", "8ae8d752ab4218c84e59a7b2ce69becb30cc6393"),
    "fihria": ("fihriaLab/fihrIA-ASR-1.7B", "2d32f2426891705769b512abc4481f68683cb39c"),
}
LANGUAGE_PREFIX = re.compile(r"^language\s+[A-Za-z]+\s*(?:<asr_text>)?\s*")


def prepare(engine, root):
    if engine == "whisperx":
        import whisperx
        from faster_whisper.utils import download_model
        from whisperx.alignment import DEFAULT_ALIGN_MODELS_HF, DEFAULT_ALIGN_MODELS_TORCH

        download_model("turbo", output_dir=str(root / "model"))
        whisperx.load_model(str(root / "model"), "cpu", compute_type="int8", vad_method="silero")
        for language in ALIGNMENT_LANGUAGES:
            if language in DEFAULT_ALIGN_MODELS_HF or language in DEFAULT_ALIGN_MODELS_TORCH:
                try:
                    whisperx.load_align_model(language, "cpu")
                except (OSError, ValueError, RuntimeError) as error:
                    print(f"Alignement indisponible pour {language}: {error}", file=sys.stderr)
    else:
        from huggingface_hub import snapshot_download

        repo, revision = MODELS[engine]
        snapshot_download(repo, revision=revision, local_dir=root / "model",
                          allow_patterns=["*.json", "*.safetensors", "*.txt", "*.model"])
        qwen(engine, root / "model")
    (root / "ready").write_text(engine, encoding="ascii")


def qwen(engine, path):
    import torch
    from qwen_asr import Qwen3ASRModel

    cuda = torch.cuda.is_available() and os.environ.get("APPEL_STT_DEVICE") != "cpu"
    if cuda and torch.cuda.mem_get_info(0)[0] < 5 * 1024**3:
        print("Mémoire vidéo occupée. Transcription sur le processeur.", file=sys.stderr)
        cuda = False
    device = "cuda:0" if cuda else "cpu"
    dtype = torch.bfloat16 if device != "cpu" and torch.cuda.is_bf16_supported() else (
        torch.float16 if device != "cpu" else torch.float32)
    model = Qwen3ASRModel.from_pretrained(
        str(path), dtype=dtype, device_map=device, max_inference_batch_size=1, max_new_tokens=256,
    )

    def infer(audio):
        if engine == "moulsot":
            return model.transcribe(audio=(audio, 16000), language="Arabic")[0].text
        # fihrIA uses a custom tokenizer with different EOS IDs from upstream Qwen.
        prompt = ("<|im_start|>system\n<|im_end|>\n"
                  "<|im_start|>user\n<|audio_start|><|audio_pad|><|audio_end|><|im_end|>\n"
                  "<|im_start|>assistant\n")
        inputs = model.processor(text=prompt, audio=audio, sampling_rate=16000, return_tensors="pt")
        inputs = inputs.to(model.model.device).to(model.model.dtype)
        with torch.inference_mode():
            output = model.model.generate(**inputs, max_new_tokens=256, do_sample=False,
                                          eos_token_id=model.processor.tokenizer.eos_token_id)
        tokens = output.sequences if hasattr(output, "sequences") else output
        return model.processor.batch_decode(tokens[:, inputs["input_ids"].shape[1]:],
                                            skip_special_tokens=True)[0]

    return infer


def transcribe(engine, root, job):
    import numpy as np

    recording = np.memmap(job["pcm"], dtype="<i2", mode="r", offset=job["offset"],
                          shape=(job["length"] * 16,))
    if engine == "whisperx":
        import whisperx
        from whisperx.alignment import DEFAULT_ALIGN_MODELS_HF, DEFAULT_ALIGN_MODELS_TORCH

        audio = recording.astype("float32") / 32768
        language = job["language"]
        model = whisperx.load_model(str(root / "model"), "cpu", compute_type="int8",
                                    vad_method="silero", language=None if language == "auto" else language)
        result = model.transcribe(audio, batch_size=4)
        del model
        segments = result["segments"]
        language = result["language"]
        supported = language in DEFAULT_ALIGN_MODELS_HF or language in DEFAULT_ALIGN_MODELS_TORCH
        if segments and supported and language in ALIGNMENT_LANGUAGES:
            try:
                aligner, metadata = whisperx.load_align_model(language, "cpu")
                segments = whisperx.align(segments, aligner, metadata, audio, "cpu")["segments"]
            except (OSError, ValueError, RuntimeError) as error:
                print(f"Alignement indisponible pour {language}: {error}", file=sys.stderr)
        return [{"start": round(s["start"] * 1000), "end": round(s["end"] * 1000),
                 "text": s["text"], "words": [
                     {"start": round(w["start"] * 1000), "end": round(w["end"] * 1000), "text": w["word"]}
                     for w in s.get("words", ()) if "start" in w and "end" in w
                 ]} for s in segments]

    infer = qwen(engine, root / "model")
    rows = []
    for start, end in job["parts"]:
        audio = recording[start * 16:end * 16].astype("float32") / 32768
        text = LANGUAGE_PREFIX.sub("", infer(audio).strip()).strip()
        if text:
            rows.append({"start": start, "end": end, "text": text})
    return rows


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("engine", choices=(*MODELS, "whisperx"))
    parser.add_argument("root", type=Path)
    parser.add_argument("--prepare", action="store_true")
    parser.add_argument("--job", type=Path)
    parser.add_argument("--output", type=Path)
    options = parser.parse_args()
    if options.prepare:
        prepare(options.engine, options.root)
    else:
        job = json.loads(options.job.read_text(encoding="utf-8"))
        rows = transcribe(options.engine, options.root, job)
        options.output.write_text(json.dumps(rows, ensure_ascii=False), encoding="utf-8")


if __name__ == "__main__":
    main()
