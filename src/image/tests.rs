use super::*;

/// A PNG of the given colour type and bit depth from raw (unfiltered) rows, stored uncompressed.
fn png(width: u32, height: u32, depth: u8, color: u8, chunks: &[(&[u8; 4], &[u8])], rows: &[Vec<u8>]) -> Vec<u8> {
    fn chunk(out: &mut Vec<u8>, ty: &[u8; 4], data: &[u8]) {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        out.extend_from_slice(ty);
        out.extend_from_slice(data);
        out.extend_from_slice(&[0, 0, 0, 0]);
    }
    let mut out = vec![137, 80, 78, 71, 13, 10, 26, 10];
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[depth, color, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    for (ty, data) in chunks {
        chunk(&mut out, ty, data);
    }
    let mut raw = Vec::new();
    for r in rows {
        raw.push(0);
        raw.extend_from_slice(r);
    }
    // zlib, one stored block.
    let mut z = vec![0x78, 0x01, 1];
    z.extend_from_slice(&(raw.len() as u16).to_le_bytes());
    z.extend_from_slice(&(!(raw.len() as u16)).to_le_bytes());
    z.extend_from_slice(&raw);
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&(b << 16 | a).to_be_bytes());
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

fn argb(img: Known<Option<Image>>) -> Vec<u32> {
    match img {
        Known::Is(Some(Image { pixels: Pixels::Argb(p), .. })) => p,
        other => panic!("{other:?}"),
    }
}

#[test]
fn png_colour_types() {
    let rgba = png(2, 1, 8, 6, &[], &[vec![1, 2, 3, 4, 250, 251, 252, 0]]);
    assert_eq!(reader(&rgba), Known::Is(Some(Format::Png)));
    assert_eq!(reader_size(&rgba, Format::Png), Known::Is(Some((2, 1))));
    assert_eq!(argb(read(&rgba)), vec![0x04010203, 0x00FAFBFC]);
    // Grey goes through the JDK's linear-to-sRGB table: 254 shows as white.
    let grey = png(3, 1, 8, 0, &[], &[vec![0, 254, 255]]);
    assert_eq!(argb(read(&grey)), vec![0xFF000000, 0xFFFFFFFF, 0xFFFFFFFF]);
    // Packed grey is a linear ramp.
    let g2 = png(4, 1, 2, 0, &[], &[vec![0b00_01_10_11]]);
    assert_eq!(argb(read(&g2)), vec![0xFF000000, 0xFF555555, 0xFFAAAAAA, 0xFFFFFFFF]);
    // A grey tRNS of 1-bit samples is compared after scaling to 8 bits: 1 is never matched.
    let g1 = png(2, 1, 1, 0, &[(b"tRNS", &[0, 1])], &[vec![0b0100_0000]]);
    assert_eq!(argb(read(&g1)), vec![0xFF000000, 0xFFFFFFFF]);
    let g1 = png(2, 1, 1, 0, &[(b"tRNS", &[0, 0])], &[vec![0b0100_0000]]);
    assert_eq!(argb(read(&g1)), vec![0x00000000, 0xFFFFFFFF]);
    // RGB with a tRNS colour.
    let rgb = png(2, 1, 8, 2, &[(b"tRNS", &[0, 1, 0, 2, 0, 3])], &[vec![1, 2, 3, 1, 2, 4]]);
    assert_eq!(argb(read(&rgb)), vec![0x00010203, 0xFF010204]);
    // A palette of three entries at 8 bits: rounded up to four (the fourth black), then padded
    // with that last one.
    let pal = png(3, 1, 8, 3, &[(b"PLTE", &[255, 0, 0, 0, 255, 0, 0, 0, 255]), (b"tRNS", &[128])], &[vec![0, 3, 200]]);
    assert_eq!(argb(read(&pal)), vec![0x80FF0000, 0xFF000000, 0xFF000000]);
    // 16-bit RGB rounds to 8 bits as ComponentColorModel does.
    let rgb16 = png(1, 1, 16, 2, &[], &[vec![0x80, 0x80, 0, 0, 0xFF, 0xFF]]);
    assert_eq!(argb(read(&rgb16)), vec![0xFF800000 | 0xFF]);
}

#[test]
fn png_failures() {
    let bad_depth = png(1, 1, 3, 0, &[], &[vec![0]]);
    assert_eq!(reader_size(&bad_depth, Format::Png), Known::Is(None));
    assert_eq!(read(&bad_depth), Known::Is(None));
    let mut truncated = png(2, 2, 8, 0, &[], &[vec![1, 2], vec![3, 4]]);
    truncated.truncate(truncated.len() - 20);
    assert_eq!(read(&truncated), Known::Unknown);
}

#[test]
fn webp_headers() {
    let mut lossless = b"RIFF\0\0\0\0WEBPVP8L\0\0\0\0\x2f".to_vec();
    // width 48, height 32: 14 bits each, minus one.
    let v: u32 = 47 | 31 << 14;
    lossless.extend_from_slice(&v.to_le_bytes());
    lossless.push(0);
    assert_eq!(webp_header(&lossless), Some(WebpHeader { format: "VP8L", width: 48, height: 32 }));
    assert_eq!(reader(&lossless), Known::Is(None));
    assert_eq!(lint_size(&lossless, true), Known::Is(Some((48, 32))));
    assert_eq!(lint_size(&lossless, false), Known::Is(None));
    // The size is taken only when a byte follows it.
    lossless.pop();
    assert_eq!(webp_header(&lossless), Some(WebpHeader { format: "VP8L", width: 0, height: 0 }));
    assert_eq!(webp_header(b"RIFF\0\0\0\0WEBPVP8Z"), None);
}

/// `GREENLIGHT_IMAGE_DUMP=<dir>`: prints, for each file of the directory (sorted), what the
/// Java harness prints, to compare with ImageIO.
#[test]
fn dump() {
    let Some(dir) = std::env::var_os("GREENLIGHT_IMAGE_DUMP") else { return };
    let mut names: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).collect();
    names.sort();
    let mut out = String::new();
    for path in names {
        let b = std::fs::read(&path).unwrap();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        out.push_str(&format!("file {name}\n"));
        match reader(&b) {
            Known::Unknown => out.push_str("reader ?\n"),
            Known::Is(None) => out.push_str("reader none\n"),
            Known::Is(Some(f)) => {
                out.push_str(&format!("reader {}\n", f.name()));
                match reader_size(&b, f) {
                    Known::Is(Some((w, h))) => out.push_str(&format!("size {w} {h}\n")),
                    Known::Is(None) => out.push_str("size none\n"),
                    Known::Unknown => out.push_str("size ?\n"),
                }
            }
        }
        let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
        let (sw, sh) = match (Format::by_suffix(ext), reader(&b)) {
            (Some(f), Known::Is(Some(g))) if f == g => match reader_size(&b, f) {
                Known::Is(Some(s)) => s,
                _ => (0, 0),
            },
            _ => (0, 0),
        };
        out.push_str(&format!("suffix {sw} {sh}\n"));
        match read(&b) {
            Known::Unknown => out.push_str("read ?\n"),
            Known::Is(None) => out.push_str("read null\n"),
            Known::Is(Some(img)) => {
                out.push_str(&format!("read {} {}\n", img.width, img.height));
                for y in 0..img.height {
                    let row: Vec<String> = (0..img.width).map(|x| img.rgb(x, y).map_or("????????".to_string(), |v| format!("{v:08x}"))).collect();
                    out.push_str(&row.join(" "));
                    out.push('\n');
                }
            }
        }
    }
    let to = std::env::var("GREENLIGHT_IMAGE_DUMP_OUT").unwrap_or_else(|_| "/dev/stdout".into());
    std::fs::write(to, out).unwrap();
}
