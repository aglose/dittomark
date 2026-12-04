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
}
