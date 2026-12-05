//! GIF as the JDK's `GIFImageReader` reads its first image: the size of that image's descriptor,
//! and its pixels through the local (else global) colour table as an `IndexColorModel` padded to
//! 2, 4, 16 or 256 entries, whose entry at the graphic control extension's transparent index (at
//! most the last entry) has alpha 0. LZW as the reader decodes it. Damage the reader
//! would read its own way (data that ends before the image does, an out-of-sequence code, an
//! index past the table, an interlaced image of fewer than five rows, whose empty passes it fills
//! from the data anyway) is `Unknown`.

use super::{Image, Known, Pixels};

/// The first image: its descriptor's fields, its colour table and where its data starts.
struct First<'a> {
    width: u32,
    height: u32,
    interlaced: bool,
    table: Option<&'a [u8]>,
    /// The transparent index of the last graphic control extension before the image.
    transparent: Option<usize>,
    data: usize,
}

fn u16le(b: &[u8], at: usize) -> u32 {
    u16::from_le_bytes([b[at], b[at + 1]]) as u32
}

/// Sub-blocks from `at` to the empty one: where they end, if the file holds them.
fn skip_blocks(b: &[u8], mut at: usize) -> Option<usize> {
    loop {
        let len = *b.get(at)? as usize;
        at += 1 + len;
        if len == 0 {
            return Some(at);
        }
        if at > b.len() {
            return None;
        }
    }
}

/// `readHeader`, `locateImage(0)` and `readMetadata`, for a file the GIF reader takes.
fn first(b: &[u8]) -> Option<First<'_>> {
    if b.len() < 13 {
        return None;
    }
    let packed = b[10];
    let mut at = 13;
    let mut global = None;
    let mut transparent = None;
    if packed & 0x80 != 0 {
        let n = 3 << ((packed & 7) + 1);
        global = Some(b.get(at..at + n)?);
        at += n;
    }
    loop {
        match *b.get(at)? {
            0x2c => {
                let d = b.get(at + 1..at + 10)?;
                let (width, height) = (u16le(d, 4), u16le(d, 6));
                let flags = d[8];
                at += 10;
                let mut table = global;
                if flags & 0x80 != 0 {
                    let n = 3 << ((flags & 7) + 1);
                    table = Some(b.get(at..at + n)?);
                    at += n;
                }
                return Some(First { width, height, interlaced: flags & 0x40 != 0, table, transparent, data: at });
            }
            0x21 => {
                let label = *b.get(at + 1)?;
                at += 2;
                if label == 0xf9 {
                    // A graphics control extension of four bytes and its terminator.
                    if *b.get(at)? != 4 || *b.get(at + 5)? != 0 {
                        return None;
                    }
                    transparent = (b[at + 1] & 1 != 0).then_some(b[at + 4] as usize);
                    at += 6;
                } else if label == 0x01 || label == 0xff {
                    // A first block of the stated length, then sub-blocks.
                    at += 1 + *b.get(at)? as usize;
                    at = skip_blocks(b, at)?;
                } else {
                    at = skip_blocks(b, at)?;
                }
            }
            // The trailer, or another block type: the reader throws.
            _ => return None,
        }
    }
}

/// `getWidth(0)`, `getHeight(0)`.
pub(super) fn size(b: &[u8]) -> Known<Option<(u32, u32)>> {
    match first(b) {
        Some(f) => Known::Is(Some((f.width, f.height))),
        None => Known::Unknown,
    }
}

/// `ImageIO.read`.
pub(super) fn decode(b: &[u8]) -> Known<Option<Image>> {
    let Some(f) = first(b) else { return Known::Unknown };
    let Some(table) = f.table else { return Known::Unknown };
    let (w, h) = (f.width as usize, f.height as usize);
    if w == 0 || h == 0 || (f.interlaced && h < 5) {
        return Known::Unknown;
    }
    let Some(&init) = b.get(f.data) else { return Known::Unknown };
    if !(1..=8).contains(&init) {
        return Known::Unknown;
    }
    // The data sub-blocks, joined; they must end with the empty one.
    let mut data = Vec::new();
    let mut at = f.data + 1;
    loop {
        let Some(&len) = b.get(at) else { return Known::Unknown };
        let len = len as usize;
        if len == 0 {
            break;
        }
        let Some(chunk) = b.get(at + 1..at + 1 + len) else { return Known::Unknown };
        data.extend_from_slice(chunk);
        at += 1 + len;
    }

    // LZW, least significant bit first.
    let clear = 1usize << init;
    let eoi = clear + 1;
    let mut prefix = [u16::MAX; 4096];
    let mut suffix = [0u8; 4096];
    let mut first_byte = [0u8; 4096];
    let mut length = [1u16; 4096];
    for i in 0..clear {
        suffix[i] = i as u8;
        first_byte[i] = i as u8;
    }
    let mut next = clear + 2;
    let mut code_size = init as usize + 1;
    let mut old: Option<usize> = None;
    let (mut bitpos, total_bits) = (0usize, data.len() * 8);
    let mut pixels: Vec<u8> = Vec::with_capacity(w * h);
    let mut string = [0u8; 4096];
    loop {
        if bitpos + code_size > total_bits {
            // No more data: the reader stops as at the end code.
            break;
        }
        let mut code = 0usize;
        for i in 0..code_size {
            let bit = bitpos + i;
            code |= ((data[bit / 8] >> (bit % 8)) as usize & 1) << i;
        }
        bitpos += code_size;
        if code == clear {
            next = clear + 2;
            code_size = init as usize + 1;
            old = None;
            continue;
        }
        if code == eoi {
            break;
        }
        let entry = if code < next {
            code
        } else if code == next {
            match old {
                Some(o) => o,
                None => return Known::Unknown,
            }
        } else {
            return Known::Unknown;
        };
        if let Some(o) = old {
            if next < 4096 {
                prefix[next] = o as u16;
                suffix[next] = first_byte[entry];
                first_byte[next] = first_byte[o];
                length[next] = length[o] + 1;
                next += 1;
                if next == 1 << code_size && next < 4096 {
                    code_size += 1;
                }
            }
        }
        let len = length[code] as usize;
        let mut c = code;
        for i in (0..len).rev() {
            string[i] = suffix[c];
            c = prefix[c] as usize;
        }
        pixels.extend_from_slice(&string[..len]);
        if pixels.len() >= w * h {
            break;
        }
        old = Some(code);
    }
    if pixels.len() < w * h {
        // The reader would go on reading zero bits past the data, and leave what it does not
        // reach at index 0.
        return Known::Unknown;
    }
    let order: Vec<usize> = if f.interlaced {
        let mut o = Vec::with_capacity(h);
        for (start, step) in [(0, 8), (4, 8), (2, 4), (1, 2)] {
            o.extend((start..h).step_by(step));
        }
        o
    } else {
        (0..h).collect()
    };
    let entries = table.len() / 3;
    let lut_len = match entries {
        2 => 2,
        4 => 4,
        8 | 16 => 16,
        _ => 256,
    };
    let transparent = f.transparent.map(|t| t.min(lut_len - 1));
    let mut idx = vec![0u8; w * h];
    for (r, &y) in order.iter().enumerate() {
        idx[y * w..(y + 1) * w].copy_from_slice(&pixels[r * w..(r + 1) * w]);
    }
    let mut argb = Vec::with_capacity(w * h);
    for &i in &idx {
        let i = i as usize;
        if i >= entries {
            return Known::Unknown;
        }
        let alpha = if Some(i) == transparent { 0 } else { 0xFF00_0000 };
        argb.push(alpha | (table[i * 3] as u32) << 16 | (table[i * 3 + 1] as u32) << 8 | table[i * 3 + 2] as u32);
    }
    Known::Is(Some(Image { width: f.width, height: f.height, pixels: Pixels::Argb(argb) }))
}
