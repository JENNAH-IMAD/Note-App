use std::{env, fs, path::PathBuf};
#[path = "src/brand.rs"]
mod brand;

fn icon_png(size: u32) -> Vec<u8> {
    let pix: Vec<u8> = (0..size)
        .flat_map(|y| (0..size).flat_map(move |x| brand::pixel(x, y, size)))
        .collect();
    let mut p = vec![];
    {
        let mut enc = png::Encoder::new(&mut p, size, size);
        enc.set_color(png::ColorType::Rgba);
        enc.write_header().unwrap().write_image_data(&pix).unwrap();
    }
    p
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/brand.rs");
    let sizes = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256];
    let mut ico = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut images = Vec::new();
    let header_size = 6 + 16 * sizes.len();
    for size in sizes {
        let png = icon_png(size);
        // In ICONDIRENTRY a zero dimension denotes 256 pixels.
        let side = size as u8;
        ico.extend([side, side, 0, 0, 1, 0, 32, 0]);
        ico.extend((png.len() as u32).to_le_bytes());
        ico.extend(((header_size + images.len()) as u32).to_le_bytes());
        images.extend(png);
    }
    ico.extend(images);
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("Studio.ico");
    fs::write(&path, ico).unwrap();
    let mut res = tauri_winres::WindowsResource::new();
    res.set_icon(path.to_str().unwrap());
    res.set("ProductName", "NoteAI");
    res.set(
        "FileDescription",
        "NoteAI • Réunions, notes et assistant IA",
    )
    .set("OriginalFilename", "AppelStudio.exe");
    res.compile()
        .expect("Windows icon resource compilation failed");
}
