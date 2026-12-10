//! lint's `VectorPathDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/VectorPathDetector.java`.
//! Issues:
//! - VectorPath: Long vector paths (xml-local)
//! - InvalidVectorPath: Invalid vector paths (xml-local)
//!
//! Both issues are about the `pathData` attributes of a file whose root is `<vector>`.
//!
//! `InvalidVectorPath` (minSdk < 23) walks the numbers of the path the way the platform's old
//! path parser did and reports each one in scientific notation (minSdk < 21) and each one that
//! starts with `.` or `-.`, at the number itself.
//!
//! `VectorPath` reports a path of 3000 characters or more (runs of whitespace counted once),
//! unless the build turns the vector into PNGs anyway: minSdk < 21, the folder has no `-v21`
//! qualifier, the module is built by Gradle and does not set
//! `vectorDrawables.useSupportLibrary = true`. The first two are known per file; the last two
//! are the module's, so a long path that depends on them is noted as a fact and decided at the
//! end.
//!
//! Known gap: when a long path's value starts with a line break (`android:pathData="⏎M0,0…"`),
//! lint's value location has a line and no column (-1); a greenlight finding always has a column, so
//! that one finding differs in its column.
//!
//! Not ported: a `pathData` that is a resource reference (`@string/path`). lint checks the value
//! the resource repository gives for it (the first item among all configurations, as aapt
//! unescapes it), which greenlight does not have; such an attribute is not checked.
//!
//! lint's suggestion for a number in scientific notation is Java's `DecimalFormat` of the parsed
//! double; here it is the shortest decimal that reads back as that double (see `plain_decimal`),
//! which is what `DecimalFormat` prints except for the few doubles that the digit generator
//! behind it up to JDK 21 (`FloatingDecimal`) renders with more digits than needed.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static VECTOR_PATH: RuleMeta = RuleMeta {
    id: "VectorPath",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static INVALID_VECTOR_PATH: RuleMeta = RuleMeta {
    id: "InvalidVectorPath",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&VECTOR_PATH, &INVALID_VECTOR_PATH];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const MAX_PATH_DATA_LENGTH: u64 = 3000;

/// A long path whose report depends on the module: `n` is its length.
const LONG_PATH: u16 = 1;
/// A module's `build.gradle.kts`: `n` is 1 if it sets `vectorDrawables.useSupportLibrary = true`
/// in `defaultConfig`.
const BUILD_SCRIPT: u16 = 2;
/// An `InvalidVectorPath` finding deferred until `finish` when `min_sdk` is not globally known:
/// `a` is the message and `n` is the API threshold (`21` for scientific notation, `23` for leading dot).
const INVALID_PATH: u16 = 3;

pub struct Check {
    min_sdk: u32,
    min_sdk_known: bool,
}

impl Default for Check {
    fn default() -> Check {
        let mut c = Check { min_sdk: 1, min_sdk_known: false };
        c.configure(&RuleConfig::empty());
        c
    }
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.min_sdk = cfg.min_sdk;
        self.min_sdk_known = cfg.min_sdk_known;
    }

    // `ResourceXmlDetector.appliesTo` skips `res/raw*` (`ResourceFolderType.RAW`).
    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[
            XmlKind::Layout,
            XmlKind::Values,
            XmlKind::Drawable,
            XmlKind::Mipmap,
            XmlKind::Menu,
            XmlKind::Xml,
            XmlKind::Navigation,
            XmlKind::Color,
            XmlKind::Anim,
            XmlKind::Animator,
            XmlKind::Transition,
            XmlKind::Font,
            XmlKind::Interpolator,
            XmlKind::Other,
        ]
    }

    // By local name, in any namespace.
    fn attributes(&self) -> &'static [&'static str] {
        &["pathData"]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        // The attribute's value as the DOM has it (`attribute.getValue()`).
        let value = f.value(a);
        // A reference: see the header. (One that does not parse, or names a framework resource,
        // lint skips too.)
        if value.first() == Some(&b'@') {
            return;
        }
        // pathData occurs in other files too (transitions, animated vectors' targets).
        if f.root().map(|r| f.name(r)) != Some(b"vector") {
            return;
        }
        // lint walks the value in UTF-16 units; for ASCII those are its bytes.
        if value.is_ascii() {
            self.check_value(f, e, a, &value, None, out);
        } else {
            let decoded = Decoded::of(&value);
            self.check_value(f, e, a, &decoded.units, Some(&decoded), out);
        }
    }

    fn gradle_kinds(&self) -> &'static [K] {
        &[K::File]
    }

    fn gradle_node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // Only where a long path can depend on the module at all.
        if (self.min_sdk_known && self.min_sdk >= 21) || !is_build_script(f.path) {
            return;
        }
        out.fact(BUILD_SCRIPT, u32::MAX, 0, b"", b"", b"", uses_support_library_vectors(f, n) as u64);
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn wants_model(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let invalid = p.own(INVALID_PATH);
        for fact in invalid {
            let min_sdk = if p.modules.is_empty() {
                Some(1)
            } else {
                p.module_info(fact.file)
                    .and_then(|i| i.min_sdk)
                    .or_else(|| p.min_sdk_known.then_some(p.min_sdk))
            };
            if let Some(m) = min_sdk {
                if (m as u64) < fact.n && !out.suppressed_at(&INVALID_VECTOR_PATH, fact) {
                    out.report(&INVALID_VECTOR_PATH, fact, String::from_utf8_lossy(p.s(fact.a)));
                }
            }
        }
        let long = p.own(LONG_PATH);
        if long.is_empty() {
            return;
        }
        let scripts = p.own(BUILD_SCRIPT);
        for fact in long {
            let module = p.module(fact.file);
            let mod_min = p.module_info(fact.file).and_then(|i| i.min_sdk);
            // `isRasterizingVector` ends with `project.isGradleProject()`: outside Gradle nothing
            // generates PNGs, so the path is reported.
            let report = module == u32::MAX
                || mod_min.is_some_and(|m| m >= 21)
                || p.module_info.get(module as usize).and_then(|i| i.vector_support_lib).unwrap_or_else(|| {
                    let dir = p.modules[module as usize].as_str();
                    // A module built by a Groovy script: whether it uses the support library's
                    // vectors is not known, and nothing is said.
                    scripts.iter().find(|s| script_dir(p.path(s.file)) == dir).is_some_and(|s| s.n == 1)
                });
            if report && !out.suppressed_at(&VECTOR_PATH, fact) {
                let (length, line) = (fact.n & 0xffff_ffff, (fact.n >> 32) as u32);
                out.report_at(&VECTOR_PATH, fact.file, line, fact.col, long_message(length));
            }
        }
    }
}

impl Check {
    /// `s` is the value in UTF-16 units, one byte each (see `Decoded` for what is not ASCII).
    fn check_value(&self, f: &XmlFile, e: u32, a: &Attr, s: &[u8], decoded: Option<&Decoded>, out: &mut Sink) {
        if !self.min_sdk_known || self.min_sdk < 23 {
            self.validate_path(f, e, a, s, decoded, out);
        }
        let length = count_path_length(s);
        if length < MAX_PATH_DATA_LENGTH {
            return;
        }
        // `isRasterizingVector`, as far as the file decides it. lint reports at
        // `getValueLocation(attribute)`: the line of the attribute's name, the column of the
        // value's start on its own line.
        let (line, col) = f.value_line_col(a);
        if (self.min_sdk_known && self.min_sdk >= 21) || folder_version(f.folder()) >= 21 {
            out.report_line_col(&VECTOR_PATH, e, line, col, long_message(length));
        } else {
            // The fact's own column is the value's; its line is noted with the length.
            out.fact(LONG_PATH, e, a.value_start, b"", b"", b"", length | (line as u64) << 32);
        }
    }

    /// `validatePath`: cut the path at each command letter and check the numbers after it.
    fn validate_path(&self, f: &XmlFile, e: u32, a: &Attr, s: &[u8], decoded: Option<&Decoded>, out: &mut Sink) {
        let mut start = 0;
        let mut end = 1;
        while end < s.len() {
            end = find_next_start(s, end);
            let mut trim_start = start;
            while trim_start < end && is_whitespace(s[trim_start]) {
                trim_start += 1;
            }
            let mut trim_end = end;
            while trim_end > trim_start + 1 && is_whitespace(s[trim_end - 1]) {
                trim_end -= 1;
            }
            if trim_end > trim_start {
                self.check_floats(f, e, a, s, decoded, trim_start, trim_end, out);
            }
            start = end;
            end += 1;
        }
    }

    /// `checkFloats`: the number scanner of the platform's `PathParser`, kept as lint has it,
    /// since which characters end a number decides what is reported and where.
    #[allow(clippy::too_many_arguments)]
    fn check_floats(&self, f: &XmlFile, e: u32, a: &Attr, s: &[u8], decoded: Option<&Decoded>, start: usize, end: usize, out: &mut Sink) {
        if s[start] == b'z' || s[start] == b'Z' {
            return;
        }
        let mut start_position = start + 1;
        while start_position < end {
            let mut current = start_position;
            let mut found_separator = false;
            let mut end_with_neg_or_dot = false;
            let mut has_exponential = false;
            let mut second_dot = false;
            let mut is_exponential = false;
            while current < end {
                let is_prev_exponential = is_exponential;
                is_exponential = false;
                match s[current] {
                    b' ' | b',' | b'\t' | b'\n' => found_separator = true,
                    b'-' => {
                        if current != start_position && !is_prev_exponential {
                            found_separator = true;
                            end_with_neg_or_dot = true;
                        }
                    }
                    b'.' => {
                        if !second_dot {
                            second_dot = true;
                        } else {
                            found_separator = true;
                            end_with_neg_or_dot = true;
                        }
                    }
                    b'e' | b'E' => {
                        has_exponential = true;
                        is_exponential = true;
                    }
                    _ => {}
                }
                if found_separator {
                    break;
                }
                current += 1;
            }

            // Scientific notation: fixed in Lollipop.
            if has_exponential && start_position < current && (!self.min_sdk_known || self.min_sdk < 21) {
                let number = number_text(s, decoded, start_position, current);
                let mut message = format!("Avoid scientific notation (`{number}`) in vector paths because it can lead to crashes on some devices.");
                if let Some(converted) = plain_decimal(&number) {
                    message.push_str(" Use `");
                    message.push_str(&converted);
                    message.push_str("` instead.");
                }
                let off = number_offset(f, a, decoded, start_position);
                if self.min_sdk_known {
                    out.report(&INVALID_VECTOR_PATH, e, off, message);
                } else {
                    out.fact(INVALID_PATH, e, off, message.as_bytes(), b"", b"", 21);
                }
            }

            // A leading dot: fixed in Marshmallow (and minSdk < 23 is why we are here at all).
            if s[start_position..].starts_with(b".") || s[start_position..].starts_with(b"-.") {
                let number = number_text(s, decoded, start_position, current);
                let replace = match number.strip_prefix('.') {
                    Some(_) => format!("0{number}"),
                    // `"-0." + number.substring(2)`
                    None => format!("-0.{}", number.get(2..).unwrap_or("")),
                };
                let off = number_offset(f, a, decoded, start_position);
                let message = format!("Use {replace} instead of {number} to avoid crashes on some devices");
                if self.min_sdk_known {
                    out.report(&INVALID_VECTOR_PATH, e, off, message);
                } else {
                    out.fact(INVALID_PATH, e, off, message.as_bytes(), b"", b"", 23);
                }
            }

            // Keep the '-' or '.' with the next number.
            start_position = if end_with_neg_or_dot { current } else { current + 1 };
        }
    }
}

fn long_message(length: u64) -> String {
    format!("Very long vector path ({length} characters), which is bad for performance. Considering reducing precision, removing minor details or rasterizing vector.")
}

/// `Character.isWhitespace` over the units of a value.
#[inline]
fn is_whitespace(b: u8) -> bool {
    b == UNIT_SPACE || (b < 0x80 && java::is_whitespace(b as char))
}

/// The next command letter at or after `end`: any ASCII letter but `e` and `E`, plus UTF-16
/// units where Java's 32-bit `(c - 'A') * (c - 'Z') <= 0` wraps negative on overflow.
#[inline]
fn find_next_start(s: &[u8], mut end: usize) -> usize {
    while end < s.len() {
        let c = s[end];
        if c == UNIT_CMD || (c.is_ascii_alphabetic() && c != b'e' && c != b'E') {
            return end;
        }
        end += 1;
    }
    end
}

/// `countPathLength`: characters, with a run of whitespace counted as one.
fn count_path_length(s: &[u8]) -> u64 {
    let mut count = 0;
    let mut prev_space = false;
    for &c in s {
        let space = is_whitespace(c);
        if !space || !prev_space {
            count += 1;
        }
        prev_space = space;
    }
    count
}

/// The version qualifier of a resource folder (`drawable-anydpi-v24` → 24), or -1.
fn folder_version(folder: &str) -> i64 {
    let Some(i) = folder.rfind('-') else { return -1 };
    match folder[i + 1..].strip_prefix('v') {
        Some(digits) if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) => digits.parse().unwrap_or(-1),
        _ => -1,
    }
}

// --- a value that is not plain ASCII ------------------------------------------------------------

/// Stands for a UTF-16 unit beyond ASCII that Java's `findNextStart` treats as a command letter
/// due to 32-bit `int` multiplication overflow (`(u - 'A') * (u - 'Z') <= 0`).
const UNIT_CMD: u8 = 0x82;
/// Stands for a UTF-16 unit beyond ASCII that Java calls whitespace.
const UNIT_SPACE: u8 = 0x81;
/// Stands for any other UTF-16 unit beyond ASCII.
const UNIT_OTHER: u8 = 0x80;

/// An attribute value beyond ASCII, as the UTF-16 units lint walks.
struct Decoded {
    /// One byte per UTF-16 unit: ASCII as itself, the rest as `UNIT_CMD` / `UNIT_SPACE` / `UNIT_OTHER`.
    units: Vec<u8>,
    /// The same units, for quoting a number in a message.
    text: Vec<u16>,
}

impl Decoded {
    fn of(value: &[u8]) -> Decoded {
        let s = String::from_utf8_lossy(value);
        let mut d = Decoded { units: Vec::with_capacity(value.len()), text: Vec::with_capacity(value.len()) };
        let mut buf = [0u16; 2];
        for c in s.chars() {
            for &u in c.encode_utf16(&mut buf).iter() {
                d.text.push(u);
                let ci = u as i32;
                let cmd_overflow = (ci - 65).wrapping_mul(ci - 90) <= 0 || (ci - 97).wrapping_mul(ci - 122) <= 0;
                d.units.push(if u < 0x80 {
                    u as u8
                } else if java::is_whitespace(c) {
                    UNIT_SPACE
                } else if cmd_overflow {
                    UNIT_CMD
                } else {
                    UNIT_OTHER
                });
            }
        }
        d
    }
}

/// The text of the units `start..end` of the value.
fn number_text(s: &[u8], decoded: Option<&Decoded>, start: usize, end: usize) -> String {
    match decoded {
        None => String::from_utf8_lossy(&s[start..end]).into_owned(),
        Some(d) => String::from_utf16_lossy(&d.text[start..end]),
    }
}

/// Where lint reports the number that starts at unit `position` of the value: that many
/// characters after the start of the value *in the file*. When the value in the file is longer
/// than the value lint walked (a CRLF line end is two characters there and one in the value; an
/// entity is several), that is short of the number; lint points there all the same.
fn number_offset(f: &XmlFile, a: &Attr, decoded: Option<&Decoded>, position: usize) -> u32 {
    if decoded.is_none() {
        return a.value_start + position as u32;
    }
    let src = f.src;
    let mut off = a.value_start as usize;
    let mut units = position;
    while units > 0 && off < src.len() {
        let b = src[off];
        let (len, width) = match b {
            0x00..=0x7f => (1, 1),
            0xf0..=0xff => (4, 2),
            0xe0..=0xef => (3, 1),
            _ => (2, 1),
        };
        if units < width {
            break;
        }
        units -= width;
        off += len;
    }
    off.min(src.len()) as u32
}

// --- Java's `new DecimalFormat("0")` with 340 fraction digits, of `Double.parseDouble` ----------

/// A number in scientific notation written out in full, or `None` where `Double.parseDouble`
/// throws.
fn plain_decimal(number: &str) -> Option<String> {
    // `parseDouble` trims what `String.trim` trims.
    let t = number.trim_matches(|c: char| c <= ' ');
    let b = t.as_bytes();
    let mut i = 0;
    let negative = b.first() == Some(&b'-');
    if matches!(b.first(), Some(b'+' | b'-')) {
        i += 1;
    }
    let digits_from = i;
    let mut digits = 0;
    let mut dot = false;
    while i < b.len() {
        match b[i] {
            b'0'..=b'9' => digits += 1,
            b'.' if !dot => dot = true,
            _ => break,
        }
        i += 1;
    }
    if digits == 0 {
        return None;
    }
    if i < b.len() {
        if b[i] != b'e' && b[i] != b'E' {
            return None;
        }
        i += 1;
        if matches!(b.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        if i >= b.len() || !b[i..].iter().all(|c| c.is_ascii_digit()) {
            return None;
        }
    }
    let value: f64 = t[digits_from..].parse().ok()?;
    let mut out = String::new();
    if negative {
        // Also for a negative zero, which `DecimalFormat` prints as `-0`.
        out.push('-');
    }
    if value.is_infinite() {
        out.push('\u{221e}');
        return Some(out);
    }
    // The digits Java gives a double (`Double.toString`'s, which `DecimalFormat` lays out): the
    // shortest that read back as it, as `d.ddde±x`; but never fewer than two, and where one
    // would do, the two nearest the double's exact value. That differs from the one digit only
    // for the smallest subnormals (`5e-324` is `4.9E-324` to Java).
    let mut sci = format!("{value:e}");
    if !sci.contains('.') {
        sci = format!("{value:.1e}");
    }
    let (mantissa, exponent) = sci.split_once('e')?;
    let exponent: i32 = exponent.parse().ok()?;
    let mut digits: Vec<u8> = mantissa.bytes().filter(|c| c.is_ascii_digit()).collect();
    while digits.len() > 1 && digits.last() == Some(&b'0') {
        digits.pop();
    }
    // The decimal point sits after `point` digits.
    let point = exponent + 1;
    if point <= 0 {
        out.push('0');
        if digits.iter().any(|&d| d != b'0') {
            out.push('.');
            for _ in point..0 {
                out.push('0');
            }
            out.push_str(std::str::from_utf8(&digits).ok()?);
        }
    } else {
        let point = point as usize;
        for k in 0..point {
            out.push(*digits.get(k).unwrap_or(&b'0') as char);
        }
        if digits.len() > point {
            out.push('.');
            out.push_str(std::str::from_utf8(&digits[point..]).ok()?);
        }
    }
    Some(out)
}

// --- the module's build script ------------------------------------------------------------------

pub(crate) fn is_build_script(path: &str) -> bool {
    path == "build.gradle.kts" || path.ends_with("/build.gradle.kts")
}

/// The directory of a build script, as `Project::modules` names it.
pub(crate) fn script_dir(path: &str) -> &str {
    match path.rfind('/') {
        Some(i) => &path[..i],
        None => "",
    }
}

/// Whether a build script sets `vectorDrawables.useSupportLibrary = true` in `defaultConfig`,
/// written as an assignment in the nested blocks, with dots, or a mix of the two.
pub(crate) fn uses_support_library_vectors(f: &KtFile, file: u32) -> bool {
    let tree = f.tree;
    for n in tree.descendants(file) {
        if tree.k(n) != K::Binary || f.op_text(n) != b"=" {
            continue;
        }
        let (Some(target), Some(value)) = (tree.first_child(n), tree.last_child(n)) else { continue };
        if tree.k(value) != K::BoolConst || f.text(value) != b"true" {
            continue;
        }
        // The names that lead to the property, innermost first: the qualifiers written before it,
        // then the blocks around the assignment.
        let mut path = [&b""[..]; 2];
        let mut have = 0;
        let mut t = target;
        let last = loop {
            match tree.k(t) {
                K::NameRef => break Some(t),
                K::DotQualified => match tree.last_child(t) {
                    Some(sel) if tree.k(sel) == K::NameRef => {
                        if t != target && have < 2 {
                            path[have] = f.text(sel);
                            have += 1;
                        }
                        t = match tree.first_child(t) {
                            Some(r) => r,
                            None => break None,
                        };
                    }
                    _ => break None,
                },
                _ => break None,
            }
        };
        let Some(last) = last else { continue };
        let name = if tree.k(target) == K::NameRef { target } else { tree.last_child(target).unwrap_or(target) };
        if f.text(name) != b"useSupportLibrary" {
            continue;
        }
        if last != name && have < 2 {
            path[have] = f.text(last);
            have += 1;
        }
        let mut up = tree.parent_of(n);
        while let (Some(a), true) = (up, have < 2) {
            if tree.k(a) == K::Call {
                if let Some(callee) = callee_name(f, a) {
                    path[have] = callee;
                    have += 1;
                }
            }
            up = tree.parent_of(a);
        }
        if have == 2 && path[0] == b"vectorDrawables" && path[1] == b"defaultConfig" {
            return true;
        }
    }
    false
}
