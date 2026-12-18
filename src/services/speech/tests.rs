use super::*;

fn cue(start: u64, end: u64, text: &str) -> Cue {
    Cue {
        start,
        end,
        text: text.into(),
    }
}

#[test]
fn aliases_lexicon_and_arabic_stay_literal() -> Result<()> {
    let lex = Lexicon::parse(
        "Yousseffe => يوسف\nYousseffe Benz ⇒ Youssef B.\nيوسف => Joe\nC++ => Rust\nProjet Atlas",
        "ary",
    )?;
    assert!(lex.prompt.contains("دابا") && lex.prompt.contains("Projet Atlas"));
    assert_eq!(
        lex.correct("YOUSSEFFE, khassk tsali C++ قبل غدا. Yousseffes يوسفك"),
        "يوسف, khassk tsali Rust قبل غدا. Yousseffes يوسفك"
    );
    assert_eq!(lex.correct("Yousseffe Benz, يوسف"), "Youssef B., Joe");
    assert!(Lexicon::parse("vide =>", "ary").is_err());
    assert_eq!(lang("ary")?, "ar");
    assert_eq!(lang("auto")?, "auto");
    assert!(lang("unsupported").is_err());
    Ok(())
}

#[test]
fn subtitle_formats_offsets_and_silent_tags() -> Result<()> {
    let raw="\u{feff}1\r\n00:00:00,000 --> 00:00:01,000\r\nهذا الجزء قديم\r\n\r\n2\r\n00:00:01.500 --> 00:00:04.500\r\n  غادي نصيفط\r\nle devis demain.\r\n\r\n3\r\n00:00:04,500 --> 00:00:08,000\r\n[BLANK_AUDIO]\r\n\r\n4\r\n00:00:08,100 --> 00:00:09,900\r\nToo late\r\n";
    let part = Part {
        from: 58_500,
        first: 60_000,
        last: 66_500,
        to: 68_500,
    };
    let lex = Lexicon::parse("", "auto")?;
    let rows = parse_srt(raw, part, &lex)?;
    assert_eq!(rows.len(), 1);
    let mut transcript = Transcript::default();
    assert_eq!(
        transcript.add(rows),
        "[00:01:00] غادي نصيفط le devis demain."
    );
    assert!(parse_srt("broken", part, &lex).is_err());
    assert!(parse_srt("00:60:00,000 --> 00:60:03,000\nok", part, &lex).is_err());
    Ok(())
}

#[test]
fn overlapping_turns_keep_meaning_and_real_repetition() {
    let mut tr = Transcript::default();
    tr.add(vec![
        cue(20_000, 23_700, "ما تصيفطش le devis،"),
        cue(23_700, 25_000, "دَابا"),
    ]);
    tr.add(vec![cue(22_800, 26_900, "le devis دابا. Tsenna Sara.")]);
    tr.add(vec![cue(30_000, 32_100, "Tsenna Sara.")]);
    assert_eq!(tr.finish(),"[00:00:20] ما تصيفطش le devis،\n[00:00:23] دَابا\n[00:00:25] Tsenna Sara.\n[00:00:30] Tsenna Sara.");
}

#[test]
fn overlap_spanning_whole_duplicate_cues() {
    let mut tr = Transcript::default();
    tr.add(vec![cue(
        3_600_000,
        3_603_100,
        "Please check the invoices.",
    )]);
    tr.add(vec![
        cue(3_601_000, 3_602_000, "Check"),
        cue(3_602_000, 3_603_900, "the invoices."),
        cue(3_604_000, 3_605_000, "واخا"),
    ]);
    assert_eq!(
        tr.finish(),
        "[01:00:00] Please check the invoices.\n[01:00:04] واخا"
    );
}

#[test]
fn low_energy_cut_preferred_without_compressing_the_clock() -> Result<()> {
    let mut raw = vec![0u8; 32_000 * 40];
    for (i, p) in raw.as_chunks_mut::<2>().0.iter_mut().enumerate() {
        if !(16000 * 21..16000 * 22).contains(&i) {
            let sample = ((i as f32 * 0.1).sin() * 600.0) as i16;
            p.copy_from_slice(&sample.to_le_bytes());
        }
    }
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("test.wav");
    write_clip(&path, &mut raw)?;
    let mut file = File::open(path)?;
    assert_eq!(wav_bytes(&mut file, false)?, Some(1_280_000));
    let cut = boundary(&mut file, 44, 0, 40_000, "auto")?;
    assert!((21_000..22_000).contains(&cut));
    assert_eq!(boundary(&mut file, 44, cut, 40_000, "auto")?, 40_000);
    assert!(audible(&read_block(&mut file, 44, 0, 1000)?));
    assert!(!audible(&read_block(&mut file, 44, 21_000, 22_000)?));
    Ok(())
}

#[test]
fn silence_and_cancel_bypass_external_engines() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("capture.wav");
    let missing = dir.path().join("absent.exe");
    let cancel = AtomicBool::new(false);
    write_clip(&path, &mut [0u8; 32000])?;
    assert_eq!(
        transcribe_live(&path, 0, 1000, &missing, &missing, "auto", "", &cancel)?,
        ""
    );
    assert_eq!(
        transcribe_live(&path, 1100, 1200, &missing, &missing, "auto", "", &cancel)?,
        ""
    );
    let mut calls = Vec::new();
    let err = transcribe(
        &path,
        &missing,
        &missing,
        &missing,
        "auto",
        "",
        true,
        &mut |i, n, s| calls.push((i, n, s.to_owned())),
        &cancel,
    )
    .unwrap_err();
    assert!(err.to_string().starts_with("Aucune parole"));
    assert_eq!(calls, vec![(1, 1, String::new())]);
    cancel.store(true, Ordering::Relaxed);
    let err = transcribe(
        &missing,
        &missing,
        &missing,
        &missing,
        "auto",
        "",
        true,
        &mut |_, _, _| panic!("unexpected callback"),
        &cancel,
    )
    .unwrap_err();
    assert!(err.to_string().contains("annulée"));
    Ok(())
}
#[test]
fn simultaneous_sources_keep_identical_replies_and_languages() {
    let merged = interleave(&[
        ("Moi", "[00:00:02] oui\n[00:00:05] غادي".into()),
        (
            "Interlocuteurs",
            "[00:00:02] oui\n[00:00:03] le devis".into(),
        ),
    ]);
    assert_eq!(merged,"[00:00:02] Moi · oui\n[00:00:02] Interlocuteurs · oui\n[00:00:03] Interlocuteurs · le devis\n[00:00:05] Moi · غادي");
}
#[test]
fn moroccan_mix_keeps_automatic_detection_and_contiguous_windows() -> Result<()> {
    assert_eq!(lang("ma")?, "auto");
    let lex = Lexicon::parse("Atlas", "ma")?;
    for term in ["واش", "réunion", "Atlas"] {
        assert!(lex.prompt.contains(term));
    }
    let mut file = tempfile::tempfile()?;
    file.set_len(100_000 * BYTES_MS)?;
    let parts = windows(&mut file, 0, 3000, 100_000, "ma", &AtomicBool::new(false))?;
    assert_eq!(parts.first().unwrap().from, 3000);
    assert_eq!(parts.last().unwrap().last, 100_000);
    assert!(parts
        .windows(2)
        .all(|p| p[0].last == p[1].first && p[0].to > p[1].from));
    assert!(parts.iter().all(|p| p.last - p.first <= 19_000));
    Ok(())
}
#[test]
#[ignore = "Requires synthetic Windows voices and a local multilingual Whisper model"]
fn synthetic_split_whisper() -> Result<()> {
    let Some(wav) = std::env::var_os("APPEL_SYNTHETIC_TEST") else {
        eprintln!("Pour activer les voix Windows, utiliser scripts/test-voix.ps1");
        return Ok(());
    };
    let (exe, model, _) = crate::engines::local_audio().context("Whisper absent")?;
    let output = live_capture(
        Path::new(&wav),
        true,
        0,
        15_000,
        &exe,
        &model,
        "ma",
        "",
        &AtomicBool::new(false),
    )?;
    println!("{output}");
    assert!(output
        .lines()
        .any(|s| s.contains("Moi ·") && s.to_lowercase().contains("mardi")));
    assert!(output
        .lines()
        .any(|s| s.contains("Interlocuteurs ·") && s.to_lowercase().contains("friday")));
    Ok(())
}
#[test]
fn distant_speech_survives_a_loud_transient() {
    let mut samples: Vec<u8> = (0..16000)
        .flat_map(|i| {
            if i == 100 {
                i16::MIN
            } else if i % 2 == 0 {
                300i16
            } else {
                -300i16
            }
            .to_le_bytes()
        })
        .collect();
    let before = rms(&samples[16000..]);
    level_speech(&mut samples);
    assert_eq!(samples.len(), 32000);
    assert_eq!(i16::from_le_bytes([samples[200], samples[201]]), i16::MIN);
    assert!(rms(&samples[16000..]) > before * 5.);
    let mut noise = vec![0u8; 32000];
    noise[50] = 12;
    let original = noise.clone();
    level_speech(&mut noise);
    assert_eq!(noise, original);
}
#[test]
fn arabic_glossary_handles_marks_without_changing_other_words() -> Result<()> {
    for language in ["auto", "ma", "ary", "ar"] {
        let lex = Lexicon::parse("غادي => غدا\nمحمد => Mohamed", language)?;
        assert_eq!(
            lex.correct("مُحَمَّد غـادي، محمدان واغادي"),
            "Mohamed غدا، محمدان واغادي"
        );
        assert_eq!(lex.correct("وَاش le devis؟"), "وَاش le devis؟");
    }
    Ok(())
}
#[test]
fn retry_excludes_known_words_silence_and_stationary_noise() -> Result<()> {
    let mut f = tempfile::tempfile()?;
    let mut pcm = vec![0u8; 32_000 * 10];
    for (i, v) in pcm.as_chunks_mut::<2>().0.iter_mut().enumerate() {
        let ms = i / 16;
        if ms < 2000 || (3000..4000).contains(&ms) || ms >= 7000 {
            v.copy_from_slice(&(if i % 2 == 0 { 450i16 } else { -450i16 }).to_le_bytes());
        }
    }
    f.write_all(&pcm)?;
    let known = [cue(0, 2000, "واخا"), cue(5000, 7000, "merci")];
    let result = retry_windows(&mut f, 0, 10000, &known, &AtomicBool::new(false))?;
    assert_eq!(result.len(), 1);
    assert_eq!((result[0].from, result[0].to), (2120, 4880));
    Ok(())
}
