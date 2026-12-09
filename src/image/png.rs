//! PNG as the JDK's `PNGImageReader` reads it, for `ImageIO.read` (which asks it to ignore
//! metadata).
//!
//! - The header must be the signature and a 13-byte `IHDR` with a valid combination; else the
//!   reader throws.
//! - The chunks before the image: for every colour type but palette, all are skipped up to the
//!   first `IDAT` except `tRNS`. A palette image has every chunk parsed up to `IEND`; greenlight
//!   follows only those it parses as the JDK does (`PLTE`, `tRNS`, `IDAT`, `IEND`, the fixed-size
//!   ones and text), and anything else is `Unknown`.
//! - The destination image is the first of `getImageTypes`: grey through the JDK's linear-grey to
//!   sRGB table (`GRAY_TO_SRGB`), packed grey of 1, 2 or 4 bits as a linear ramp, 16-bit samples
//!   to 8 bits as `ComponentColorModel` rounds them, a palette padded to `2^bitDepth` entries with
//!   its last (rounded-up) entry and alpha 255.
//! - A grey or RGB `tRNS` colour makes a pixel transparent when the decoded sample (scaled to 8
//!   bits first, for grey of fewer bits) equals the chunk's value.
//! - The image data: the `IDAT` chunks in a row, inflated. A stream that gives too little is an
//!   error; one with more than the image, a wrong checksum or a damaged trailer is `Unknown`
//!   (whether the JDK reads that far depends on its buffers).

use super::{Image, Known, Pixels};
use crate::classpath::inflate::inflate_end;

pub(super) struct Header {
    pub width: u32,
    pub height: u32,
    pub bit_depth: u32,
    pub color_type: u32,
    pub interlace: bool,
}

/// `readHeader`: the signature and `IHDR`, validated.
pub(super) fn header(b: &[u8]) -> Result<Header, ()> {
    if b.len() < 33 || !b.starts_with(&[137, 80, 78, 71, 13, 10, 26, 10]) || be32(b, 8) != 13 || &b[12..16] != b"IHDR" {
        return Err(());
    }
    let (width, height) = (be32(b, 16), be32(b, 20));
    let (bit_depth, color_type, compression, filter, interlace) = (b[24] as u32, b[25] as u32, b[26], b[27], b[28]);
    if width == 0 || height == 0 || width > i32::MAX as u32 || height > i32::MAX as u32 {
        return Err(());
    }
    if ![1, 2, 4, 8, 16].contains(&bit_depth) || ![0, 2, 3, 4, 6].contains(&color_type) {
        return Err(());
    }
    if (color_type == 3 && bit_depth == 16) || (matches!(color_type, 2 | 4 | 6) && bit_depth < 8) {
        return Err(());
    }
    if compression != 0 || filter != 0 || interlace > 1 {
        return Err(());
    }
    Ok(Header { width, height, bit_depth, color_type, interlace: interlace == 1 })
}

fn be32(b: &[u8], at: usize) -> u32 {
    u32::from_be_bytes(b[at..at + 4].try_into().unwrap())
}

/// The `tRNS` colour of a grey or RGB image, as read (16-bit values).
enum Trns {
    None,
    Gray(u32),
    Rgb(u32, u32, u32),
}

/// `ImageIO.read` of a file that starts with the PNG signature.
pub(super) fn decode(b: &[u8]) -> Known<Option<Image>> {
    let Ok(h) = header(b) else { return Known::Is(None) };
    // Pixels a 32-bit index can hold; much larger images are not what icons are.
    if (h.width as u64) * (h.height as u64) > (1 << 26) {
        return Known::Unknown;
    }
    let mut pos = 33;
    let mut trns = Trns::None;
    let mut palette_alpha: Option<Vec<u8>> = None;
    let mut plte: Option<(Vec<u8>, usize)> = None;
    let mut idat_start = None;
    // The chunks before the image data (and, for a palette image, after it, up to `IEND`).
    loop {
        if pos + 8 > b.len() {
            // `readInt` past the end: the reader throws.
            return Known::Unknown;
        }
        let len = be32(b, pos) as usize;
        let ty = &b[pos + 4..pos + 8];
        if len > i32::MAX as usize - 4 {
            return Known::Unknown;
        }
        let data_end = pos + 8 + len;
        if data_end + 4 > b.len() {
            return Known::Unknown;
        }
        let data = &b[pos + 8..data_end];
        if h.color_type != 3 {
            match ty {
                b"IDAT" => {
                    idat_start = Some(pos);
                    break;
                }
                b"tRNS" => {
                    // `parse_tRNS_chunk`: a chunk of the wrong length is skipped with a warning.
                    match h.color_type {
                        0 if len == 2 => trns = Trns::Gray(u16::from_be_bytes([data[0], data[1]]) as u32),
                        2 if len == 6 => {
                            let v = |i: usize| u16::from_be_bytes([data[i], data[i + 1]]) as u32;
                            trns = Trns::Rgb(v(0), v(2), v(4));
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        } else {
            match ty {
                b"IDAT" => {
                    if plte.is_none() {
                        // "Required PLTE chunk missing".
                        return Known::Is(None);
                    }
                    idat_start.get_or_insert(pos);
                }
                b"IEND" => break,
                b"PLTE" => {
                    if plte.is_some() || len % 3 != 0 || len == 0 {
                        return Known::Unknown;
                    }
                    let max = 1usize << h.bit_depth;
                    let entries = (len / 3).min(max);
                    let rounded = if entries > 16 {
                        256
                    } else if entries > 4 {
                        16
                    } else if entries > 2 {
                        4
                    } else {
                        2
                    };
                    let mut rgb = vec![0u8; rounded * 3];
                    rgb[..entries * 3].copy_from_slice(&data[..entries * 3]);
                    plte = Some((rgb, rounded));
                }
                b"tRNS" => {
                    let Some((_, rounded)) = &plte else { return Known::Unknown };
                    // More entries than the palette's (rounded) size: the extras are skipped.
                    let n = if len > *rounded { *rounded } else { len };
                    palette_alpha = Some(data[..n].to_vec());
                }
                // Parsed as fixed-size records: the chunk must be exactly that long.
                b"gAMA" if len == 4 => {}
                b"cHRM" if len == 32 => {}
                b"sRGB" if len == 1 => {}
                b"pHYs" if len == 9 => {}
                b"tIME" if len == 7 => {}
                b"bKGD" if len == 1 => {}
                b"sBIT" if len == 3 => {}
                // Skipped when metadata is ignored.
                b"iTXt" | b"zTXt" => {}
                b"tEXt" => {
                    // A keyword of 1 to 79 Latin-1 characters ended by a zero byte.
                    match data.iter().position(|&c| c == 0) {
                        Some(k) if (1..80).contains(&k) => {}
                        _ => return Known::Unknown,
                    }
                }
                _ => {
                    // Any other known chunk is parsed in ways not followed here; an unknown one is
                    // kept as bytes.
                    const KNOWN: [&[u8]; 18] = [
                        b"IHDR", b"PLTE", b"IDAT", b"IEND", b"bKGD", b"cHRM", b"gAMA", b"hIST", b"iCCP", b"iTXt", b"pHYs",
                        b"sBIT", b"sPLT", b"sRGB", b"tEXt", b"tIME", b"tRNS", b"zTXt",
                    ];
                    if KNOWN.contains(&ty) {
                        return Known::Unknown;
                    }
                }
            }
        }
        pos = data_end + 4;
    }
    let Some(idat) = idat_start else { return Known::Unknown };

    // The `IDAT` chunks in a row (`PNGImageDataEnumeration`).
    let mut z = Vec::new();
    let mut p = idat;
    while p + 8 <= b.len() && &b[p + 4..p + 8] == b"IDAT" {
        let len = be32(b, p) as usize;
        let end = (p + 8).saturating_add(len);
        if end > b.len() {
            return Known::Unknown;
        }
        z.extend_from_slice(&b[p + 8..end]);
        p = end + 4;
    }

    let channels = match h.color_type {
        0 | 3 => 1,
        2 => 3,
        4 => 2,
        _ => 4,
    };
    let bits_per_pixel = channels * h.bit_depth as usize;
    let bpp = (bits_per_pixel / 8).max(1);
    let passes: &[(u32, u32, u32, u32)] = if h.interlace {
        &[(0, 0, 8, 8), (4, 0, 8, 8), (0, 4, 4, 8), (2, 0, 4, 4), (0, 2, 2, 4), (1, 0, 2, 2), (0, 1, 1, 2)]
    } else {
        &[(0, 0, 1, 1)]
    };
    let pass_dims = |&(x0, y0, dx, dy): &(u32, u32, u32, u32)| -> (usize, usize) {
        let pw = if h.width > x0 { (h.width - x0).div_ceil(dx) } else { 0 };
        let ph = if h.height > y0 { (h.height - y0).div_ceil(dy) } else { 0 };
        (pw as usize, ph as usize)
    };
    let mut need = 0usize;
    for pass in passes {
        let (pw, ph) = pass_dims(pass);
        if pw > 0 && ph > 0 {
            need += ph * (1 + (pw * bits_per_pixel).div_ceil(8));
        }
    }

    // zlib: a two-byte header, deflate, the Adler-32 of the data.
    if z.len() < 2 || (z[0] & 0x0f) != 8 || (z[0] >> 4) > 7 || ((z[0] as u32) << 8 | z[1] as u32) % 31 != 0 || z[1] & 0x20 != 0 {
        return Known::Unknown;
    }
    let mut raw = vec![0u8; need + 1];
    let (written, used) = match inflate_end(&z[2..], &mut raw) {
        Ok(r) => r,
        Err(_) => return Known::Unknown,
    };
    if written < need {
        // The stream ends before the image does: `EOFException`.
        return Known::Is(None);
    }
    if written != need || z.len() < 2 + used + 4 || be32(&z, 2 + used) != adler32(&raw[..need]) {
        return Known::Unknown;
    }
    raw.truncate(need);

    // The samples of each pixel, unfiltered, into the destination image.
    let (w, ht) = (h.width as usize, h.height as usize);
    let mut samples = vec![0u16; w * ht * channels];
    let mut at = 0usize;
    for pass in passes {
        let (pw, ph) = pass_dims(pass);
        if pw == 0 || ph == 0 {
            continue;
        }
        let row_len = (pw * bits_per_pixel).div_ceil(8);
        let mut prior = vec![0u8; row_len];
        for py in 0..ph {
            let filter = raw[at];
            let mut cur = raw[at + 1..at + 1 + row_len].to_vec();
            at += 1 + row_len;
            if !unfilter(filter, &mut cur, &prior, bpp) {
                // "Unknown row filter type": the reader throws.
                return Known::Is(None);
            }
            let y = pass.1 as usize + py * pass.3 as usize;
            for px in 0..pw {
                let x = pass.0 as usize + px * pass.2 as usize;
                let o = (y * w + x) * channels;
                for c in 0..channels {
                    samples[o + c] = sample(&cur, px * channels + c, h.bit_depth);
                }
            }
            prior = cur;
        }
    }

    let n = w * ht;
    let mut argb = Vec::with_capacity(n);
    match h.color_type {
        0 => {
            if h.bit_depth == 16 {
                return Known::Unknown;
            }
            match trns {
                Trns::Gray(t) => {
                    // Grey and alpha, 8-bit samples (scaled up from fewer bits).
                    let max = (1u32 << h.bit_depth) - 1;
                    for &s in &samples {
                        let v = if h.bit_depth == 8 { s as u32 } else { (s as u32 * 255 + max / 2) / max };
                        let a = if v == t { 0 } else { 255 };
                        let g = GRAY_TO_SRGB[v as usize] as u32;
                        argb.push(a << 24 | g << 16 | g << 8 | g);
                    }
                }
                _ if h.bit_depth == 8 => {
                    for &s in &samples {
                        let g = GRAY_TO_SRGB[s as usize] as u32;
                        argb.push(0xFF00_0000 | g << 16 | g << 8 | g);
                    }
                }
                _ => {
                    // Packed grey: an `IndexColorModel` ramp, `i * 255 / (2^bits - 1)`.
                    let max = (1u32 << h.bit_depth) - 1;
                    for &s in &samples {
                        let g = s as u32 * 255 / max;
                        argb.push(0xFF00_0000 | g << 16 | g << 8 | g);
                    }
                }
            }
        }
        2 => {
            for px in samples.chunks_exact(3) {
                let (r, g, bl) = (px[0] as u32, px[1] as u32, px[2] as u32);
                let a = match trns {
                    Trns::Rgb(tr, tg, tb) if r == tr && g == tg && bl == tb => 0,
                    _ => 255,
                };
                if h.bit_depth == 16 {
                    argb.push(a << 24 | to8(r) << 16 | to8(g) << 8 | to8(bl));
                } else {
                    argb.push(a << 24 | r << 16 | g << 8 | bl);
                }
            }
        }
        3 => {
            let Some((rgb, rounded)) = plte else { return Known::Unknown };
            // `getImageTypes`: the palette padded to `2^bitDepth` with its last entry.
            let size = 1usize << h.bit_depth;
            let mut lut = vec![0u32; size.max(rounded)];
            for (i, e) in lut.iter_mut().enumerate() {
                let j = i.min(rounded - 1);
                let a = match &palette_alpha {
                    Some(al) => al.get(i).copied().unwrap_or(255) as u32,
                    None => 255,
                };
                *e = a << 24 | (rgb[j * 3] as u32) << 16 | (rgb[j * 3 + 1] as u32) << 8 | rgb[j * 3 + 2] as u32;
            }
            for &s in &samples {
                argb.push(lut[s as usize]);
            }
        }
        4 => {
            if h.bit_depth == 16 {
                return Known::Unknown;
            }
            for px in samples.chunks_exact(2) {
                let g = GRAY_TO_SRGB[px[0] as usize] as u32;
                argb.push((px[1] as u32) << 24 | g << 16 | g << 8 | g);
            }
        }
        _ => {
            for px in samples.chunks_exact(4) {
                if h.bit_depth == 16 {
                    argb.push(to8(px[3] as u32) << 24 | to8(px[0] as u32) << 16 | to8(px[1] as u32) << 8 | to8(px[2] as u32));
                } else {
                    argb.push((px[3] as u32) << 24 | (px[0] as u32) << 16 | (px[1] as u32) << 8 | px[2] as u32);
                }
            }
        }
    }
    Known::Is(Some(Image { width: h.width, height: h.height, pixels: Pixels::Argb(argb) }))
}

/// `ComponentColorModel`'s 16 to 8 bits: `(int) (v / 65535f * 255f + 0.5f)`, in `float`.
fn to8(v: u32) -> u32 {
    let f = v as f32 / 65535.0f32;
    (f * 255.0f32 + 0.5f32) as u32
}

/// Sample `i` of a row of samples of `bits` bits each.
fn sample(row: &[u8], i: usize, bits: u32) -> u16 {
    match bits {
        16 => u16::from_be_bytes([row[2 * i], row[2 * i + 1]]),
        8 => row[i] as u16,
        _ => {
            let per = 8 / bits as usize;
            let byte = row[i / per];
            let shift = 8 - bits as usize * (i % per + 1);
            ((byte >> shift) & ((1u8 << bits) - 1)) as u16
        }
    }
}

/// Undoes a row's filter; false for an unknown filter type.
fn unfilter(filter: u8, cur: &mut [u8], prior: &[u8], bpp: usize) -> bool {
    match filter {
        0 => {}
        1 => {
            for i in bpp..cur.len() {
                cur[i] = cur[i].wrapping_add(cur[i - bpp]);
            }
        }
        2 => {
            for i in 0..cur.len() {
                cur[i] = cur[i].wrapping_add(prior[i]);
            }
        }
        3 => {
            for i in 0..cur.len() {
                let left = if i >= bpp { cur[i - bpp] as u32 } else { 0 };
                cur[i] = cur[i].wrapping_add(((left + prior[i] as u32) / 2) as u8);
            }
        }
        4 => {
            for i in 0..cur.len() {
                let a = if i >= bpp { cur[i - bpp] as i32 } else { 0 };
                let b = prior[i] as i32;
                let c = if i >= bpp { prior[i - bpp] as i32 } else { 0 };
                let p = a + b - c;
                let (pa, pb, pc) = ((p - a).abs(), (p - b).abs(), (p - c).abs());
                let pred = if pa <= pb && pa <= pc {
                    a
                } else if pb <= pc {
                    b
                } else {
                    c
                };
                cur[i] = cur[i].wrapping_add(pred as u8);
            }
        }
        _ => return false,
    }
    true
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for chunk in data.chunks(5552) {
        for &x in chunk {
            a += x as u32;
            b += a;
        }
        a %= 65521;
        b %= 65521;
    }
    b << 16 | a
}

/// `getRGB` of an 8-bit sample of the JDK's linear grey colour space: the sRGB grey it shows as
/// (read from JDK 21's `ComponentColorModel` over `CS_GRAY`).
pub(super) static GRAY_TO_SRGB: [u8; 256] = include!("gray_to_srgb.in");
