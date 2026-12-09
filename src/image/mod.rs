//! What Android lint's checks learn from image files through Java's `ImageIO`: which reader takes
//! a file (its format, by content), the size that reader states, and the pixels `ImageIO.read`
//! gives, as `BufferedImage.getRGB` returns them. Also lint's own reading of a WebP header.
//!
//! The readers are those of the JDK lint runs on (no plugins are on lint's class path): PNG,
//! JPEG, GIF, BMP, WBMP and TIFF, each recognised as its `ImageReaderSpi.canDecodeInput` does. No
//! reader takes WebP: `ImageIO.read` gives `null` for it.
//!
//! Every answer is exact or `Unknown`. Pixels are decoded for PNG (every colour type and bit depth
//! but 16-bit grey, interlaced or not, `tRNS` applied as `PNGImageReader` applies it, gamma and
//! colour profiles ignored as it ignores them) and GIF (the first image, its transparent index
//! applied). A JPEG that `ImageIO` can read is opaque; its colours are not decoded.
//! What these readers would do with a file that is damaged or unusual (a checksum that does not
//! match, data after the image, an ancillary chunk of a palette image that greenlight does not
//! parse as the JDK does) is `Unknown`, and a check that would need it says nothing.

mod gif;
mod jpeg;
mod png;

/// An `ImageIO` reader, by the format it reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Png,
    Jpeg,
    Gif,
    Bmp,
    Wbmp,
    Tiff,
}

impl Format {
    /// `ImageReader.getFormatName()`: the first of the provider's format names.
    pub fn name(self) -> &'static str {
        match self {
            Format::Png => "png",
            Format::Jpeg => "JPEG",
            Format::Gif => "gif",
            Format::Bmp => "bmp",
            Format::Wbmp => "wbmp",
            Format::Tiff => "tif",
        }
    }

    /// The reader `ImageIO.getImageReadersBySuffix(suffix)` gives: the providers' suffix lists,
    /// compared with `equalsIgnoreCase` (so `PNG` is PNG's, and so is `pNg`).
    pub fn by_suffix(suffix: &str) -> Option<Format> {
        // `equalsIgnoreCase` compares upper-case forms, then lower-case ones: `ı` and `İ` are `i`,
        // `ſ` is `s`, the Kelvin sign `k`.
        let folded: String = suffix
            .chars()
            .map(|c| match c {
                'ı' | 'İ' => 'i',
                'ſ' => 's',
                '\u{212A}' => 'k',
                c => c.to_ascii_lowercase(),
            })
            .collect();
        Some(match folded.as_str() {
            "png" => Format::Png,
            "jpg" | "jpeg" => Format::Jpeg,
            "gif" => Format::Gif,
            "bmp" => Format::Bmp,
            "wbmp" => Format::Wbmp,
            "tif" | "tiff" => Format::Tiff,
            _ => return None,
        })
    }
}

/// An answer, or `Unknown` where greenlight cannot tell what `ImageIO` would say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Known<T> {
    Is(T),
    Unknown,
}

/// The reader `ImageIO.getImageReaders(stream)` gives first, if any: each provider's
/// `canDecodeInput`. Their signatures do not overlap, so the order of the registry does not
/// matter. A file that starts with two zero bytes may be WBMP, whose test reads the header and
/// the file's length: `Unknown`.
pub fn reader(bytes: &[u8]) -> Known<Option<Format>> {
    let b = bytes;
    Known::Is(if b.starts_with(&[137, 80, 78, 71, 13, 10, 26, 10]) {
        Some(Format::Png)
    } else if b.starts_with(&[0xFF, 0xD8]) {
        Some(Format::Jpeg)
    } else if b.len() >= 6 && b.starts_with(b"GIF8") && (b[4] == b'7' || b[4] == b'9') && b[5] == b'a' {
        Some(Format::Gif)
    } else if b.starts_with(b"BM") {
        Some(Format::Bmp)
    } else if b.starts_with(b"II\x2a\x00") || b.starts_with(b"MM\x00\x2a") {
        Some(Format::Tiff)
    } else if b.starts_with(&[0, 0]) {
        return Known::Unknown;
    } else {
        None
    })
}

/// `reader.getWidth(0)` and `getHeight(0)` of the reader for `format` given these bytes: `None`
/// when the reader throws (the content is not its format, or its header is bad).
pub fn reader_size(bytes: &[u8], format: Format) -> Known<Option<(u32, u32)>> {
    match format {
        Format::Png => Known::Is(png::header(bytes).ok().map(|h| (h.width, h.height))),
        Format::Gif => gif::size(bytes),
        Format::Jpeg => jpeg::size(bytes),
        Format::Bmp | Format::Wbmp | Format::Tiff => Known::Unknown,
    }
}

/// lint's `IconDetector.getSize(file)`: the size the first reader states; for a file no reader
/// takes, the size in its WebP header when its path ends with `.webp` (any case) and the width
/// read is positive; else `None`.
pub fn lint_size(bytes: &[u8], path_is_webp: bool) -> Known<Option<(u32, u32)>> {
    match reader(bytes) {
        Known::Unknown => Known::Unknown,
        Known::Is(Some(f)) => reader_size(bytes, f),
        Known::Is(None) => {
            if path_is_webp {
                if let Some(h) = webp_header(bytes) {
                    if h.width > 0 {
                        return Known::Is(Some((h.width, h.height)));
                    }
                }
            }
            // `ImageIO.read(file)`: no reader, `null`.
            Known::Is(None)
        }
    }
}

/// What lint's `WebpHeader.getWebpHeader` reads: the chunk after `RIFF....WEBP` (`VP8 `, `VP8L`,
/// `VP8X`) and the canvas size in it. A size lint could not read (the file ends too early) is 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WebpHeader {
    pub format: &'static str,
    pub width: u32,
    pub height: u32,
}

/// lint's `getWebpHeader`, byte for byte: `None` unless the file starts `RIFF`, any four bytes,
/// `WEBPVP8` and one of ` `, `L`, `X`. `InputStream.read()` gives -1 past the end; the size is
/// taken only when a byte follows the last one it uses.
pub fn webp_header(bytes: &[u8]) -> Option<WebpHeader> {
    let at = |i: usize| -> i32 { bytes.get(i).map_or(-1, |&b| b as i32) };
    if bytes.len() < 15 || &bytes[0..4] != b"RIFF" || &bytes[8..15] != b"WEBPVP8" {
        return None;
    }
    let mut h = WebpHeader { format: "", width: 0, height: 0 };
    match at(15) {
        0x4C => {
            // `L`: four bytes of length, then the signature 0x2f and 28 bits of size.
            h.format = "VP8L";
            if at(20) == 0x2f {
                let (b1, b2, b3, b4) = (at(21), at(22), at(23), at(24));
                if at(25) != -1 {
                    h.width = (((b2 & 0b111111) << 8 | b1) + 1) as u32;
                    h.height = (((b4 & 0b1111) << 10 | b3 << 2 | (b2 & 0b1100_0000) >> 6) + 1) as u32;
                }
            }
        }
        0x58 => {
            // `X`: eight bytes (chunk size, flags, reserved), then 24-bit width and height - 1.
            h.format = "VP8X";
            let b: Vec<i32> = (24..30).map(at).collect();
            if at(30) != -1 {
                h.width = ((b[0] | b[1] << 8 | b[2] << 16) + 1) as u32;
                h.height = ((b[3] | b[4] << 8 | b[5] << 16) + 1) as u32;
            }
        }
        0x20 => {
            // ` `: seven bytes, the start code 9d 01 2a, then 14-bit width and height.
            h.format = "VP8";
            if at(23) == 0x9d && at(24) == 0x01 && at(25) == 0x2a {
                let (b1, b2, b3, b4) = (at(26), at(27), at(28), at(29));
                if at(30) != -1 {
                    h.width = (b1 | ((b2 & 0b111111) << 8)) as u32;
                    h.height = (b3 | ((b4 & 0b111111) << 8)) as u32;
                }
            }
        }
        _ => return None,
    }
    Some(h)
}

/// A decoded image: what `ImageIO.read` returns, as `getRGB` reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub pixels: Pixels,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pixels {
    /// `getRGB(x, y)` of each pixel, row by row (`0xAARRGGBB`).
    Argb(Vec<u32>),
    /// Every pixel is opaque; the colours are not decoded (a JPEG).
    Opaque,
}

impl Image {
    /// `getRGB(x, y)`, when the colours are known.
    pub fn rgb(&self, x: u32, y: u32) -> Option<u32> {
        match &self.pixels {
            Pixels::Argb(p) => Some(p[(y * self.width + x) as usize]),
            Pixels::Opaque => None,
        }
    }

    /// The alpha of a pixel (0 to 255).
    pub fn alpha(&self, x: u32, y: u32) -> u32 {
        match &self.pixels {
            Pixels::Argb(p) => p[(y * self.width + x) as usize] >> 24,
            Pixels::Opaque => 255,
        }
    }
}

/// `ImageIO.read(file)`: the image, or `None` where it returns `null` (no reader takes the file)
/// or throws.
pub fn read(bytes: &[u8]) -> Known<Option<Image>> {
    match reader(bytes) {
        Known::Is(None) => Known::Is(None),
        Known::Is(Some(Format::Png)) => png::decode(bytes),
        Known::Is(Some(Format::Gif)) => gif::decode(bytes),
        Known::Is(Some(Format::Jpeg)) => match jpeg::readable(bytes) {
            Known::Is(Some((width, height))) => Known::Is(Some(Image { width, height, pixels: Pixels::Opaque })),
            _ => Known::Unknown,
        },
        _ => Known::Unknown,
    }
}

#[cfg(test)]
mod tests;
