use super::paint::*;
use anyhow::Result;
use flate2::{write::ZlibEncoder, Compression};
use std::io::{Seek, Write};
fn page(text: &[String]) -> Result<Vec<u8>> {
    let mut c = Canvas::new(1190, 1684, 2.);
    c.round(0, 0, 595, 842, 0, WHITE);
    c.txt(38, 22, 515, "APPEL STUDIO", 12, true, DIM);
    let mut y = 58;
    for line in text {
        y += c.wrap(38, y, 518, line, 13, INK) + 6;
    }
    let mut z = ZlibEncoder::new(Vec::new(), Compression::fast());
    z.write_all(&c.pixels())?;
    Ok(z.finish()?)
}
pub fn render(f: &mut std::fs::File, text: &str) -> Result<()> {
    let mut c = Canvas::new(1190, 1684, 2.);
    let mut pages = vec![vec![]];
    let mut h = 0;
    for l in text.lines() {
        let mut current = String::new();
        for word in l.split_whitespace() {
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(word);
            if current.len() > 300 {
                let n = c.measure(518, &current, 13) + 6;
                if h + n > 740 {
                    pages.push(vec![]);
                    h = 0;
                }
                pages.last_mut().unwrap().push(std::mem::take(&mut current));
                h += n;
            }
        }
        if !current.is_empty() {
            let n = c.measure(518, &current, 13) + 6;
            if h + n > 740 {
                pages.push(vec![]);
                h = 0;
            }
            pages.last_mut().unwrap().push(current);
            h += n;
        }
    }
    let count = pages.len();
    writeln!(f, "%PDF-1.4")?;
    let mut offsets = vec![];
    let mut object = |body: &[u8]| -> Result<()> {
        offsets.push(f.stream_position()?);
        writeln!(f, "{} 0 obj", offsets.len())?;
        f.write_all(body)?;
        writeln!(f, "\nendobj")?;
        Ok(())
    };
    object(b"<< /Type /Catalog /Pages 2 0 R >>")?;
    let kids = (0..count)
        .map(|i| format!("{} 0 R", 3 + i * 3))
        .collect::<Vec<_>>()
        .join(" ");
    object(format!("<< /Type /Pages /Count {count} /Kids [{kids}] >>").as_bytes())?;
    for (i, lines) in pages.iter().enumerate() {
        let id = 3 + i * 3;
        object(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /XObject << /Im {} 0 R >> >> /Contents {} 0 R >>",id+1,id+2).as_bytes())?;
        let data = page(lines)?;
        let mut img=format!("<< /Type /XObject /Subtype /Image /Width 1190 /Height 1684 /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode /Length {} >>\nstream\n",data.len()).into_bytes();
        img.extend(data);
        img.extend(b"\nendstream");
        object(&img)?;
        let draw = "q 595 0 0 842 0 0 cm /Im Do Q";
        object(format!("<< /Length {} >>\nstream\n{draw}\nendstream", draw.len()).as_bytes())?;
    }
    let pos = f.stream_position()?;
    let n = offsets.len() + 1;
    writeln!(f, "xref\n0 {n}\n0000000000 65535 f ")?;
    for offset in offsets {
        writeln!(f, "{offset:010} 00000 n ")?;
    }
    writeln!(
        f,
        "trailer\n<< /Size {n} /Root 1 0 R >>\nstartxref\n{pos}\n%%EOF"
    )?;
    Ok(())
}
#[test]
fn pdf_offsets() -> Result<()> {
    let mut f = tempfile::NamedTempFile::new()?;
    render(f.as_file_mut(), &"تقرير · Vérification\n".repeat(60))?;
    let raw = std::fs::read(f.path())?;
    let pos = String::from_utf8_lossy(&raw)
        .rsplit("startxref\n")
        .next()
        .unwrap()
        .lines()
        .next()
        .unwrap()
        .parse::<usize>()?;
    assert!(raw[pos..].starts_with(b"xref\n"));
    Ok(())
}
