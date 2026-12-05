//! JPEG headers as libjpeg (inside the JDK's `JPEGImageReader`) reads them up to the first scan:
//! the frame's size, and whether `ImageIO.read` would give an image (a baseline, extended or
//! progressive Huffman frame of 8-bit samples with one or three components: grey or colour, and
//! opaque). Anything else (fill bytes between segments, an arithmetic or lossless frame, a second
//! frame, CMYK, a header that ends early) is `Unknown`.

use super::Known;

/// The frame header before the first scan: (kind, width, height, components).
fn frame(b: &[u8]) -> Option<(u8, u32, u32, u8)> {
    if !b.starts_with(&[0xFF, 0xD8]) {
        return None;
    }
    let mut at = 2;
    let mut sof = None;
    loop {
        if *b.get(at)? != 0xFF {
            return None;
        }
        let marker = *b.get(at + 1)?;
        let len = u16::from_be_bytes([*b.get(at + 2)?, *b.get(at + 3)?]) as usize;
        if len < 2 || at + 2 + len > b.len() {
            return None;
        }
        let seg = &b[at + 4..at + 2 + len];
        match marker {
            // The first scan: the header is complete.
            0xDA => return sof,
            0xC0..=0xCF if marker != 0xC4 && marker != 0xC8 && marker != 0xCC => {
                if sof.is_some() || seg.len() < 6 {
                    return None;
                }
                let precision = seg[0];
                let height = u16::from_be_bytes([seg[1], seg[2]]) as u32;
                let width = u16::from_be_bytes([seg[3], seg[4]]) as u32;
                let n = seg[5];
                if precision != 8 || width == 0 || height == 0 || width > 65500 || height > 65500 || n == 0 || n > 4 || seg.len() != 6 + 3 * n as usize {
                    return None;
                }
                // Sampling factors 1 to 4.
                for c in 0..n as usize {
                    let s = seg[6 + 3 * c + 1];
                    if !(1..=4).contains(&(s >> 4)) || !(1..=4).contains(&(s & 15)) {
                        return None;
                    }
                }
                sof = Some((marker, width, height, n));
            }
            // Markers without a length, and the end of the image: not a plain header.
            0x01 | 0xD0..=0xD9 => return None,
            _ => {}
        }
        at += 2 + len;
    }
}

/// `getWidth(0)`, `getHeight(0)`.
pub(super) fn size(b: &[u8]) -> Known<Option<(u32, u32)>> {
    match frame(b) {
        Some((0xC0..=0xC2 | 0xC9..=0xCA, w, h, _)) => Known::Is(Some((w, h))),
        _ => Known::Unknown,
    }
}

/// The size of the image `ImageIO.read` gives, when it gives one.
pub(super) fn readable(b: &[u8]) -> Known<Option<(u32, u32)>> {
    match frame(b) {
        Some((0xC0..=0xC2, w, h, 1 | 3)) => Known::Is(Some((w, h))),
        _ => Known::Unknown,
    }
}
