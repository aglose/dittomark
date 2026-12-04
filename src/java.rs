//! `java.lang.Character`'s classifications, exactly: detekt and lint are Java programs, and where a
//! rule asks `Character.isLetter(c)`, Rust's `char::is_alphabetic` gives other answers (it is
//! Unicode's Alphabetic property, which takes in marks and numbers that Java's letters do not).
//! The tables are generated from the JDK the oracles run on (see `java_tables.rs`).

#[path = "java_tables.rs"]
mod tables;

#[inline]
fn in_table(t: &[(u32, u32)], c: char) -> bool {
    let c = c as u32;
    // ASCII and Latin-1 are most of what is asked about; the binary search handles the rest.
    match t.binary_search_by(|&(lo, hi)| {
        if hi < c {
            std::cmp::Ordering::Less
        } else if lo > c {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    }) {
        Ok(_) => true,
        Err(_) => false,
    }
}

/// `Character.isLetter`.
pub fn is_letter(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_alphabetic();
    }
    in_table(tables::LETTER, c)
}

/// `Character.isDigit`.
pub fn is_digit(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_digit();
    }
    in_table(tables::DIGIT, c)
}

/// `Character.isLetterOrDigit`.
pub fn is_letter_or_digit(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_alphanumeric();
    }
    in_table(tables::LETTER_OR_DIGIT, c)
}

/// `Character.isAlphabetic`.
pub fn is_alphabetic(c: char) -> bool {
    in_table(tables::ALPHABETIC, c)
}

/// `Character.isUpperCase`.
pub fn is_upper_case(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_uppercase();
    }
    in_table(tables::UPPER, c)
}

/// `Character.isLowerCase`.
pub fn is_lower_case(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_lowercase();
    }
    in_table(tables::LOWER, c)
}

/// `Character.isTitleCase`.
pub fn is_title_case(c: char) -> bool {
    in_table(tables::TITLE, c)
}

/// `Character.isWhitespace` (not the same as Kotlin's `Char.isWhitespace`, which is
/// `isWhitespace || isSpaceChar`).
pub fn is_whitespace(c: char) -> bool {
    in_table(tables::WHITESPACE, c)
}

/// `Character.isSpaceChar`.
pub fn is_space_char(c: char) -> bool {
    in_table(tables::SPACE_CHAR, c)
}

/// Kotlin's `Char.isWhitespace()`: `Character.isWhitespace(c) || Character.isSpaceChar(c)`.
pub fn kotlin_is_whitespace(c: char) -> bool {
    is_whitespace(c) || is_space_char(c)
}

/// `Character.isJavaIdentifierStart`.
pub fn is_java_identifier_start(c: char) -> bool {
    in_table(tables::JAVA_ID_START, c)
}

/// `Character.isJavaIdentifierPart`.
pub fn is_java_identifier_part(c: char) -> bool {
    in_table(tables::JAVA_ID_PART, c)
}

/// `Character.isIdentifierIgnorable`.
pub fn is_identifier_ignorable(c: char) -> bool {
    in_table(tables::IDENTIFIER_IGNORABLE, c)
}

/// `Character.isISOControl`.
pub fn is_iso_control(c: char) -> bool {
    in_table(tables::ISO_CONTROL, c)
}

#[path = "java_unicode_tables.rs"]
mod unicode;

/// The value of the range in `t` (sorted, disjoint `(first, last, value)`) that holds `c`.
fn range_value<T: Copy>(t: &[(u32, u32, T)], c: char) -> Option<T> {
    let c = c as u32;
    let i = t.partition_point(|&(_, hi, _)| hi < c);
    t.get(i).filter(|&&(lo, _, _)| lo <= c).map(|&(_, _, v)| v)
}

/// A name in a sorted `(name, value)` table, as `forName` looks it up: upper-cased first (Java's
/// `toUpperCase(Locale.ENGLISH)`, a full case mapping, so `ı` and `ſ` find `I` and `S`).
fn by_name<T: Copy>(t: &[(&str, T)], name: &str) -> Option<T> {
    let upper = name.to_uppercase();
    t.binary_search_by(|&(k, _)| k.cmp(upper.as_str())).ok().map(|i| t[i].1)
}

/// A `Character.UnicodeScript`, by ordinal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnicodeScript(u8);

impl UnicodeScript {
    /// `UnicodeScript.forName`: the enum constant's name or a Unicode alias (`Latn`), any case.
    pub fn for_name(name: &str) -> Option<UnicodeScript> {
        by_name(unicode::SCRIPT_NAMES, name).map(UnicodeScript)
    }

    /// `UnicodeScript.of`.
    pub fn of(c: char) -> UnicodeScript {
        UnicodeScript(range_value(unicode::SCRIPT_RANGES, c).unwrap_or(unicode::SCRIPT_UNKNOWN))
    }

    /// The enum constant's name (`LATIN`).
    pub fn name(self) -> &'static str {
        unicode::SCRIPT_IDS[self.0 as usize]
    }
}

/// A `Character.UnicodeBlock`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnicodeBlock(u16);

impl UnicodeBlock {
    /// `UnicodeBlock.forName`: the canonical name, with spaces or underscores or neither, or a
    /// historical alias, any case.
    pub fn for_name(name: &str) -> Option<UnicodeBlock> {
        by_name(unicode::BLOCK_NAMES, name).map(UnicodeBlock)
    }

    /// `UnicodeBlock.of`: `None` for a code point outside every block.
    pub fn of(c: char) -> Option<UnicodeBlock> {
        range_value(unicode::BLOCK_RANGES, c).map(UnicodeBlock)
    }

    /// The constant's name (`GREEK`).
    pub fn name(self) -> &'static str {
        unicode::BLOCK_IDS[self.0 as usize]
    }
}

/// The length of a string as Java counts it: UTF-16 code units.
pub fn utf16_len(s: &str) -> usize {
    s.chars().map(char::len_utf16).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn differs_from_rust_where_java_does() {
        // U+0345 COMBINING GREEK YPOGEGRAMMENI is Alphabetic (Rust) but not a letter (Java).
        assert!('\u{345}'.is_alphabetic() && !is_letter('\u{345}'));
        assert!(is_letter('é') && is_letter('Ж') && !is_letter('_') && !is_letter('1'));
        assert!(is_digit('٣') && !is_digit('½'));
        assert!(is_java_identifier_start('$') && is_java_identifier_start('_') && !is_java_identifier_start('1'));
        assert!(is_java_identifier_part('1') && is_java_identifier_part('\u{200B}') == is_identifier_ignorable('\u{200B}'));
        assert!(!is_whitespace('\u{A0}') && is_space_char('\u{A0}') && kotlin_is_whitespace('\u{A0}'));
        assert!(is_upper_case('Ä') && is_lower_case('ß') && !is_upper_case('1'));
        assert_eq!(utf16_len("a😀"), 3);
    }

    #[test]
    fn scripts_and_blocks() {
        let latin = UnicodeScript::for_name("Latn").unwrap();
        assert_eq!(latin.name(), "LATIN");
        assert_eq!(UnicodeScript::for_name("latin"), Some(latin));
        assert_eq!(UnicodeScript::of('a'), latin);
        assert_eq!(UnicodeScript::of('1').name(), "COMMON");
        assert_eq!(UnicodeScript::of('\u{378}').name(), "UNKNOWN");
        assert_eq!(UnicodeScript::of('\u{10FFFF}').name(), "UNKNOWN");
        assert_eq!(UnicodeScript::of('\u{20000}').name(), "HAN");
        assert_eq!(UnicodeScript::for_name("Old Italic"), None);
        let greek = UnicodeBlock::for_name("Greek and Coptic").unwrap();
        assert_eq!(greek.name(), "GREEK");
        assert_eq!(UnicodeBlock::for_name("greek"), Some(greek));
        assert_eq!(UnicodeBlock::for_name("GreekAndCoptic"), Some(greek));
        assert_eq!(UnicodeBlock::of('\u{3FF}'), Some(greek));
        assert_eq!(UnicodeBlock::of('\u{400}').map(UnicodeBlock::name), Some("CYRILLIC"));
        assert_eq!(UnicodeBlock::of('\u{2FE0}'), None);
        assert_eq!(UnicodeBlock::of('\u{10FFFF}').map(UnicodeBlock::name), Some("SUPPLEMENTARY_PRIVATE_USE_AREA_B"));
    }
}
