//! Annotations on library declarations, for the checks that are driven by them.
//!
//! `Class` says what a library class is to Kotlin. A lint check asks more: which annotations a
//! class, a method, a field or a parameter carries, with their values (`@CheckResult`,
//! `@IntRange(from = 0)`, `@RestrictTo(LIBRARY_GROUP)`), which JVM method a declaration is (the
//! API database is keyed by name and descriptor), and what a constant's value is. There are two
//! sources:
//!
//! - the class file: `RuntimeVisibleAnnotations` and `RuntimeInvisibleAnnotations` on the class,
//!   its fields and methods, and the two `…ParameterAnnotations`. androidx's annotations have
//!   class retention, so they are in the invisible ones;
//! - external annotations: `annotations.zip`, one `annotations.xml` per package, as the Android
//!   SDK ships beside `android.jar` (`data/annotations.zip`) and an aar carries inside. They
//!   hold what the class files cannot: `@IntDef` and `@StringDef` have source retention, and
//!   `android.jar` is compiled from stubs without androidx's annotations.
//!
//! `ClassAnns` is both, for one class, laid out along `Class::members` so that a member the
//! resolver found is looked up by its place. For a class Kotlin compiled the JVM method of each
//! member is the one its metadata states (`kotlin_jvm::jvm_method`); where that cannot be said
//! the member has no entry, which a check must read as unknown.
//!
//! Not read: type annotations (`RuntimeInvisibleTypeAnnotations`) and the annotations of a
//! Kotlin property itself, which the compiler puts on a synthetic `name$annotations` method (a
//! property's entry is its getter).

use super::classfile::{descriptor_name, mutf8, Annotated, ClassFile};
use super::kotlin_metadata::{self, JvmSig};
use super::zip::{Store, Zip};
use super::{kotlin_jvm, ByName, Callable, CallableKind, Jars, Res};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Where an annotation was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnnSource {
    /// `RuntimeVisibleAnnotations`: runtime retention.
    Visible,
    /// `RuntimeInvisibleAnnotations`: class (binary) retention.
    Invisible,
    /// An `annotations.xml` of an `annotations.zip`.
    External,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AnnValue {
    Bool(bool),
    /// `byte`, `short`, `int` and `long`.
    Int(i64),
    Char(u16),
    /// `float` and `double`.
    Float(f64),
    Str(Box<str>),
    /// An enum constant: its class (`androidx.annotation.RestrictTo.Scope`) and its name.
    Enum(Box<str>, Box<str>),
    /// A class literal, as Java writes the type (`java.lang.String`, `int[]`).
    Class(Box<str>),
    Ann(Box<Ann>),
    Array(Vec<AnnValue>),
    /// In an external annotation: a constant by name (`android.view.View.VISIBLE`), as the file
    /// has it. Its value is the field's (`MemberAnns::constant`).
    Ref(Box<str>),
    /// In an external annotation: an expression that is none of the above, as written.
    Expr(Box<str>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ann {
    /// The annotation's class, nested classes with dots: `androidx.annotation.IntRange`.
    pub fq: Box<str>,
    /// The values the use states, in its order. An element left out has the default
    /// (`ClassAnns::defaults` of the annotation's own class).
    pub values: Vec<(Box<str>, AnnValue)>,
    pub source: AnnSource,
}

impl Ann {
    pub fn value(&self, name: &str) -> Option<&AnnValue> {
        self.values.iter().find(|(n, _)| &**n == name).map(|(_, v)| v)
    }
}

/// A field's constant value.
#[derive(Debug, Clone, PartialEq)]
pub enum Const {
    /// `boolean` (0 or 1), `byte`, `char`, `short`, `int`, `long`: the descriptor says which.
    Int(i64),
    Float(f64),
    Str(Box<str>),
}

/// One field or method of a class file.
#[derive(Debug, Clone, PartialEq)]
pub struct MemberAnns {
    /// The JVM name (`<init>` for a constructor, `getName` for a Kotlin property's getter).
    pub name: Box<str>,
    /// The JVM descriptor: `(Ljava/lang/String;I)V`, or a field's type.
    pub desc: Box<str>,
    /// The JVM access flags.
    pub access: u16,
    pub anns: Vec<Ann>,
    /// A method's parameters' annotations, one list per parameter of the descriptor (which may
    /// start with parameters the declaration does not have: an extension's receiver, an inner
    /// class's outer instance; and end with one: a suspend function's continuation).
    pub params: Vec<Vec<Ann>>,
    /// A constant field's value.
    pub constant: Option<Const>,
}

impl MemberAnns {
    pub fn is_method(&self) -> bool {
        self.desc.starts_with('(')
    }
}

/// What a class file and the external annotations say of one class.
#[derive(Debug, Clone, PartialEq)]
pub struct ClassAnns {
    /// The class file's name: `android/view/View$OnClickListener`.
    pub internal: Box<str>,
    pub access: u16,
    /// The superclass and the interfaces, as internal names.
    pub super_class: Option<Box<str>>,
    pub interfaces: Vec<Box<str>>,
    pub anns: Vec<Ann>,
    /// One for each of `Class::members`, in their order: the field or method the member is.
    /// `None` where that cannot be said (then nothing is known of its annotations).
    pub members: Vec<Option<MemberAnns>>,
    /// For an annotation interface: its elements' defaults.
    pub defaults: Vec<(Box<str>, AnnValue)>,
}

/// A top-level Kotlin function or property: the class file it is in, and itself there.
#[derive(Debug, Clone, PartialEq)]
pub struct TopAnns {
    /// The file facade or multi-file part: `kotlin/collections/CollectionsKt___CollectionsKt`.
    pub facade: Box<str>,
    /// The annotations of that class file: those written on the source file (`@file:`).
    pub file: Vec<Ann>,
    pub member: MemberAnns,
}

const ACC_VARARGS: u16 = 0x0080;

/// A member of a class file as it is kept.
fn kept(m: &Annotated) -> MemberAnns {
    MemberAnns {
        name: mutf8(m.name).into(),
        desc: mutf8(m.desc).into(),
        access: m.access,
        anns: m.anns.clone(),
        params: m.params.clone(),
        constant: m.constant.clone(),
    }
}

/// The method among `raw` that a Kotlin member compiles to, by what its metadata says.
fn kotlin_member<'r, 'a>(raw: &'r [Annotated<'a>], member: &Callable, sig: Option<&JvmSig>) -> Option<&'r Annotated<'a>> {
    let (name, desc) = kotlin_jvm::jvm_method(member, sig?)?;
    let mut found = raw.iter().filter(|m| m.method && *mutf8(m.name) == *name && kotlin_jvm::normalized(&mutf8(m.desc)) == desc);
    let first = found.next()?;
    // Two methods whose descriptors differ only in `/` against `$`: not told apart here.
    found.next().is_none().then_some(first)
}

// ---------------------------------------------------------------------------------------------
// External annotations.

/// What an item of an `annotations.xml` is about.
#[derive(Debug, Clone, PartialEq)]
enum ExtTarget {
    Class,
    Field(Box<str>),
    /// A method by name (a constructor by its class's simple name) and its parameters' erased
    /// types as Java writes them, joined by commas: `java.lang.String,int...`.
    Method { name: Box<str>, params: Box<str>, ctor: bool },
}

#[derive(Debug, Clone, PartialEq)]
struct ExtItem {
    target: ExtTarget,
    /// The parameter the annotations are on, if not the method itself.
    param: Option<u32>,
    anns: Vec<Ann>,
}

/// The items of one `annotations.xml`, by the class each is about (with dots, nested too).
#[derive(Default)]
pub(crate) struct ExtPackage {
    classes: ByName<Vec<ExtItem>>,
}

#[cfg(test)]
impl ExtPackage {
    /// Every item as text, sorted: the class, what of it, the parameter, the annotations.
    pub(crate) fn debug_items(&self) -> Vec<(String, String, Option<u32>, Vec<String>)> {
        let mut out = Vec::new();
        for (class, items) in &self.classes {
            for item in items {
                let target = match &item.target {
                    ExtTarget::Class => "Class".to_string(),
                    ExtTarget::Field(name) => format!("Field({name})"),
                    ExtTarget::Method { name, params, ctor } => format!("Method({name}|{params}|{ctor})"),
                };
                let anns = item.anns.iter().map(|a| format!("{}({})", a.fq, a.values.iter().map(|(n, v)| format!("{n}={v:?}")).collect::<Vec<_>>().join(","))).collect();
                out.push((class.to_string(), target, item.param, anns));
            }
        }
        out.sort();
        out
    }
}

/// An `annotations.zip`: the archive, and its `annotations.xml` entries by directory.
pub(crate) struct ExtZip {
    zip: Zip,
    dirs: ByName<u32>,
}

impl ExtZip {
    fn new(zip: Zip) -> ExtZip {
        let mut dirs = ByName::default();
        for (at, name) in zip.entries() {
            if let Some(dir) = name.strip_suffix(b"/annotations.xml") {
                if let Ok(dir) = std::str::from_utf8(dir) {
                    dirs.insert(dir.into(), at);
                }
            }
        }
        ExtZip { zip, dirs }
    }

    fn open(path: &Path) -> Option<ExtZip> {
        let file = std::fs::File::open(path).ok()?;
        let len = file.metadata().ok()?.len();
        Some(ExtZip::new(Zip::open(Store::File(file, len)).ok()?))
    }
}

/// Where the external annotations of a classpath entry are, if it has any beside it: the SDK's
/// `data/annotations.zip` next to `android.jar`.
pub(crate) fn sdk_annotations_zip(entry: &Path) -> Option<PathBuf> {
    if entry.file_name()?.to_str()? != "android.jar" {
        return None;
    }
    Some(entry.parent()?.join("data").join("annotations.zip"))
}

/// Decodes the five predefined entities and numeric references of an attribute's value.
fn unescape(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let Some(end) = rest.find(';') else { break };
        let name = &rest[1..end];
        let ch = match name {
            "lt" => Some('<'),
            "gt" => Some('>'),
            "amp" => Some('&'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => name
                .strip_prefix("#x")
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .or_else(|| name.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        match ch {
            Some(c) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// The value of attribute `name` in the text of a start tag.
fn attr(tag: &str, name: &str) -> Option<String> {
    let mut rest = tag;
    loop {
        let at = rest.find(name)?;
        let before_ok = rest[..at].ends_with(|c: char| c.is_ascii_whitespace());
        let after = rest[at + name.len()..].trim_start();
        if before_ok && after.starts_with('=') {
            let v = after[1..].trim_start();
            let quote = v.chars().next().filter(|&q| q == '"' || q == '\'')?;
            let end = v[1..].find(quote)?;
            return Some(unescape(&v[1..1 + end]));
        }
        rest = &rest[at + name.len()..];
    }
}

/// `text` without its type arguments: `java.util.Map<K,V>[]` is `java.util.Map[]`.
fn erase_generics(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut depth = 0u32;
    for c in text.chars() {
        match c {
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

/// What the `name` of an `<item>` says: the class, and what of it.
fn parse_item_name(name: &str) -> Option<(Box<str>, ExtTarget, Option<u32>)> {
    let name = name.trim();
    let Some((class, rest)) = name.split_once(' ') else {
        // A class alone.
        return (name.contains('.') && !name.contains('(')).then(|| (name.into(), ExtTarget::Class, None));
    };
    let rest = rest.trim();
    let Some(open) = rest.find('(') else {
        return (!rest.contains(' ')).then(|| (class.into(), ExtTarget::Field(rest.into()), None));
    };
    let close = rest.rfind(')')?;
    if close < open {
        return None;
    }
    // After the list: nothing, or the number of the parameter annotated.
    let tail = rest[close + 1..].trim();
    let param = if tail.is_empty() { None } else { Some(tail.parse::<u32>().ok()?) };
    // Before it: the result's type (which may have spaces in its type arguments), then the
    // name. A constructor has no type and its class's simple name.
    let head = erase_generics(&rest[..open]);
    let head = head.trim();
    let (ty, method) = match head.rsplit_once(' ') {
        Some((ty, m)) => (Some(ty.trim()), m),
        None => (None, head),
    };
    if method.is_empty() {
        return None;
    }
    let simple = class.rsplit('.').next().unwrap_or(class);
    let ctor = ty.is_none();
    if ctor && method != simple {
        return None;
    }
    let params: String = erase_generics(&rest[open + 1..close]).split(',').map(str::trim).collect::<Vec<_>>().join(",");
    Some((class.into(), ExtTarget::Method { name: method.into(), params: params.into(), ctor }, param))
}

/// A value of an external annotation, which is written as a Java expression.
fn parse_ext_value(text: &str) -> AnnValue {
    let t = text.trim();
    if let Some(inner) = t.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
        // The items, split at the commas outside strings.
        let mut items = Vec::new();
        let (mut start, mut in_str, mut escaped) = (0, false, false);
        for (i, c) in inner.char_indices() {
            match c {
                _ if escaped => escaped = false,
                '\\' if in_str => escaped = true,
                '"' => in_str = !in_str,
                ',' if !in_str => {
                    items.push(parse_ext_value(&inner[start..i]));
                    start = i + 1;
                }
                _ => {}
            }
        }
        if !inner[start..].trim().is_empty() {
            items.push(parse_ext_value(&inner[start..]));
        }
        return AnnValue::Array(items);
    }
    if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') {
        let mut out = String::new();
        let mut chars = t[1..t.len() - 1].chars();
        while let Some(c) = chars.next() {
            if c != '\\' {
                out.push(c);
                continue;
            }
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some('b') => out.push('\u{8}'),
                Some('f') => out.push('\u{c}'),
                Some('0') => out.push('\0'),
                Some('u') => {
                    let hex: String = chars.by_ref().take(4).collect();
                    match u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                        Some(c) => out.push(c),
                        None => return AnnValue::Expr(t.into()),
                    }
                }
                Some(c) => out.push(c),
                None => return AnnValue::Expr(t.into()),
            }
        }
        return AnnValue::Str(out.into());
    }
    match t {
        "true" => return AnnValue::Bool(true),
        "false" => return AnnValue::Bool(false),
        _ => {}
    }
    let (neg, digits) = match t.strip_prefix('-') {
        Some(d) => (true, d),
        None => (false, t),
    };
    if digits.starts_with(|c: char| c.is_ascii_digit()) || (digits.starts_with('.') && digits.len() > 1) {
        let plain = digits.replace('_', "");
        let int = if let Some(hex) = plain.strip_prefix("0x").or_else(|| plain.strip_prefix("0X")) {
            u64::from_str_radix(hex.trim_end_matches(['l', 'L']), 16).ok().map(|v| v as i64)
        } else {
            plain.trim_end_matches(['l', 'L']).parse::<i64>().ok()
        };
        if let Some(v) = int {
            return AnnValue::Int(if neg { v.wrapping_neg() } else { v });
        }
        if let Ok(v) = plain.trim_end_matches(['f', 'F', 'd', 'D']).parse::<f64>() {
            return AnnValue::Float(if neg { -v } else { v });
        }
        return AnnValue::Expr(t.into());
    }
    let ident = |s: &str| !s.is_empty() && s.split('.').all(|p| !p.is_empty() && p.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '$') && !p.starts_with(|c: char| c.is_ascii_digit()));
    if ident(t) {
        return AnnValue::Ref(t.into());
    }
    AnnValue::Expr(t.into())
}

/// Reads an `annotations.xml`. What does not read as an item is left out.
pub(crate) fn parse_external(xml: &str, into: &mut ExtPackage) {
    // The tags, one after the other: `<item name=…>`, `<annotation name=…>` (maybe empty),
    // `<val name=… val=…/>`, and the end tags.
    let mut item: Option<(Box<str>, ExtTarget, Option<u32>, Vec<Ann>)> = None;
    let mut ann: Option<Ann> = None;
    let mut rest = xml;
    while let Some(open) = rest.find('<') {
        rest = &rest[open + 1..];
        if let Some(r) = rest.strip_prefix("!--") {
            rest = r.find("-->").map_or("", |e| &r[e + 3..]);
            continue;
        }
        // The end of the tag: the first `>` outside a quoted value.
        let mut quote = None;
        let mut end = None;
        for (i, c) in rest.char_indices() {
            match (quote, c) {
                (None, '"' | '\'') => quote = Some(c),
                (Some(q), c) if q == c => quote = None,
                (None, '>') => {
                    end = Some(i);
                    break;
                }
                _ => {}
            }
        }
        let Some(end) = end else { break };
        let tag = &rest[..end];
        rest = &rest[end + 1..];
        let empty = tag.ends_with('/');
        let word = tag.split(|c: char| c.is_ascii_whitespace() || c == '/').next().unwrap_or("");
        match word {
            "item" => {
                item = attr(tag, "name").and_then(|n| parse_item_name(&n)).map(|(c, t, p)| (c, t, p, Vec::new()));
            }
            "annotation" => {
                let Some(name) = attr(tag, "name") else { continue };
                let a = Ann { fq: name.into(), values: Vec::new(), source: AnnSource::External };
                match (empty, &mut item) {
                    (true, Some(it)) => it.3.push(a),
                    (true, None) => {}
                    (false, _) => ann = Some(a),
                }
            }
            "val" => {
                if let (Some(a), Some(v)) = (&mut ann, attr(tag, "val")) {
                    // An element without a name is `value`.
                    let name = attr(tag, "name").unwrap_or_else(|| "value".to_string());
                    a.values.push((name.into(), parse_ext_value(&v)));
                }
            }
            _ if tag.starts_with("/annotation") => {
                if let (Some(a), Some(it)) = (ann.take(), &mut item) {
                    it.3.push(a);
                }
            }
            _ if tag.starts_with("/item") => {
                if let Some((class, target, param, anns)) = item.take() {
                    if !anns.is_empty() {
                        into.classes.entry(class).or_default().push(ExtItem { target, param, anns });
                    }
                }
            }
            _ => {}
        }
    }
}

/// A method's parameters as an external annotation names them: erased types as Java writes
/// them, joined by commas, the last as `T...` for a varargs method.
fn java_params(desc: &str, varargs: bool) -> Option<String> {
    let b = desc.as_bytes();
    if b.first() != Some(&b'(') {
        return None;
    }
    let mut out: Vec<String> = Vec::new();
    let mut i = 1;
    while *b.get(i)? != b')' {
        let start = i;
        while *b.get(i)? == b'[' {
            i += 1;
        }
        if b[i] == b'L' {
            i += b[i..].iter().position(|&c| c == b';')?;
        }
        i += 1;
        out.push(descriptor_name(&b[start..i]));
    }
    if varargs {
        if let Some(last) = out.last_mut() {
            if let Some(element) = last.strip_suffix("[]") {
                *last = format!("{element}...");
            }
        }
    }
    Some(out.join(","))
}

/// Adds what the external annotations say of a class to what its file says.
fn merge_external(anns: &mut ClassAnns, items: &[ExtItem], simple: &str) {
    for item in items {
        let found: Vec<usize> = match &item.target {
            ExtTarget::Class => {
                anns.anns.extend(item.anns.iter().cloned());
                continue;
            }
            ExtTarget::Field(name) => {
                let is = |m: &MemberAnns| !m.is_method() && m.name == *name;
                anns.members.iter().enumerate().filter(|(_, m)| m.as_ref().is_some_and(is)).map(|(i, _)| i).collect()
            }
            ExtTarget::Method { name, params, ctor } => {
                let is = |m: &MemberAnns| {
                    let named = if *ctor { &*m.name == "<init>" && &**name == simple } else { m.name == *name };
                    named && m.is_method() && java_params(&m.desc, m.access & ACC_VARARGS != 0).as_deref() == Some(&**params)
                };
                anns.members.iter().enumerate().filter(|(_, m)| m.as_ref().is_some_and(is)).map(|(i, _)| i).collect()
            }
        };
        // One member, or the item is about something not told apart (or not there).
        let [at] = found[..] else { continue };
        let Some(member) = anns.members[at].as_mut() else { continue };
        match item.param {
            None => member.anns.extend(item.anns.iter().cloned()),
            // The item's parameters are the descriptor's, or it would not have matched (so an
            // inner class's constructor, whose descriptor starts with the outer instance, has
            // no external annotations here).
            Some(p) => {
                if let Some(list) = member.params.get_mut(p as usize) {
                    list.extend(item.anns.iter().cloned());
                }
            }
        }
    }
}

impl Jars {
    /// The `annotations.zip` files of the classpath, opened on the first call: the SDK's beside
    /// each `android.jar`, and the one inside each aar.
    fn external_zips(&self) -> &[ExtZip] {
        self.external.get_or_init(|| {
            let mut out = Vec::new();
            for a in &self.main.archives {
                if let Some(z) = sdk_annotations_zip(&a.path).and_then(|p| ExtZip::open(&p)) {
                    out.push(z);
                }
            }
            for (_, zip, _) in &self.aars {
                let Some(at) = zip.entries().find(|(_, name)| *name == b"annotations.zip").map(|(at, _)| at) else { continue };
                let mut inflated = 0;
                if let Some(z) = zip.read(at, &mut inflated).ok().and_then(|bytes| Zip::open(Store::Mem(bytes)).ok()) {
                    out.push(ExtZip::new(z));
                }
            }
            out
        })
    }

    /// The external annotations of the classes in the directory `dir` (`android/view`), read
    /// from every `annotations.zip` on the first call for it.
    fn external_package(&self, dir: &str) -> Arc<ExtPackage> {
        if let Some(known) = self.external_pkgs.read().unwrap_or_else(|e| e.into_inner()).get(dir) {
            return known.clone();
        }
        let mut pkg = ExtPackage::default();
        for z in self.external_zips() {
            let Some(&at) = z.dirs.get(dir) else { continue };
            let mut inflated = 0;
            if let Ok(bytes) = z.zip.read(at, &mut inflated) {
                parse_external(&String::from_utf8_lossy(&bytes), &mut pkg);
            }
        }
        self.external_pkgs.write().unwrap_or_else(|e| e.into_inner()).entry(dir.into()).or_insert(Arc::new(pkg)).clone()
    }

    /// The bytes of the class file of the class `fq` (as `load_class` finds it).
    pub(crate) fn class_bytes(&self, fq: &str) -> Option<Vec<u8>> {
        let mut name = super::slashed(fq);
        loop {
            if let Some((archive, at)) = self.find(&name) {
                return self.read(archive, at).ok();
            }
            let last = name.iter().rposition(|&b| b == b'/')?;
            name[last] = b'$';
        }
    }

    fn decode_class_anns(&self, bytes: &[u8]) -> Res<Option<ClassAnns>> {
        let file = ClassFile::parse(bytes)?;
        let attrs = file.class_attrs()?;
        let raw = file.annotated_members()?;
        let members: Vec<Option<MemberAnns>> = match &attrs.meta {
            Some(meta) if meta.kind == 1 => {
                let d = kotlin_metadata::decode_class(&meta.d1, &meta.d2, &|fq| self.class(fq), true)?;
                d.class.members.iter().zip(&d.jvm).map(|(m, sig)| kotlin_member(&raw, m, sig.as_ref()).map(kept)).collect()
            }
            // A facade or a synthetic class: not a class anyone names.
            Some(_) => return Ok(None),
            None => {
                let class = file.java_class(&attrs, &|name| self.find(name).is_some())?;
                let order = ClassFile::java_member_order(&raw);
                // The two walks of the file must agree, member for member.
                let same = order.len() == class.members.len()
                    && order.iter().zip(&class.members).all(|(&i, m)| *mutf8(raw[i].name) == *m.name && raw[i].method == (m.kind != CallableKind::JavaField));
                if !same {
                    return Err("class file: members out of step");
                }
                order.iter().map(|&i| Some(kept(&raw[i]))).collect()
            }
        };
        let (super_class, interfaces) = file.supers()?;
        let internal: Box<str> = mutf8(file.name()?).into();
        let mut anns = ClassAnns {
            access: file.access,
            super_class: super_class.map(|s| mutf8(s).into()),
            interfaces: interfaces.into_iter().map(|s| mutf8(s).into()).collect(),
            anns: file.class_annotations()?,
            members,
            defaults: raw.iter().filter_map(|m| Some((mutf8(m.name).into(), m.default.clone()?))).collect(),
            internal,
        };
        // The external annotations of its package, under the class's name with dots.
        let dir = anns.internal.rsplit_once('/').map_or("", |(d, _)| d);
        let ext = self.external_package(dir);
        let dotted = anns.internal.replace(['/', '$'], ".");
        if let Some(items) = ext.classes.get(&*dotted) {
            let simple = dotted.rsplit('.').next().unwrap_or(&dotted).to_string();
            merge_external(&mut anns, items, &simple);
        }
        Ok(Some(anns))
    }

    /// The annotations of the class `fq` (named as for `class`) and of its members, with the
    /// JVM field or method each member is. `None` where `class` gives none, and for a class
    /// whose file does not read.
    pub fn class_anns(&self, fq: &str) -> Option<Arc<ClassAnns>> {
        let shard = &self.class_anns[(super::hash(fq.as_bytes()) >> 58) as usize % super::MEMO_SHARDS];
        if let Some(known) = shard.read().unwrap_or_else(|e| e.into_inner()).get(fq) {
            return known.clone();
        }
        let start = std::time::Instant::now();
        let found = self.class_bytes(fq).and_then(|bytes| match self.decode_class_anns(&bytes) {
            Ok(found) => found.map(Arc::new),
            Err(_) => {
                self.stat_failures.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                None
            }
        });
        self.stat_nanos.fetch_add(start.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
        shard.write().unwrap_or_else(|e| e.into_inner()).entry(fq.into()).or_insert(found).clone()
    }

    /// For each of `callables(package, name)`, in their order: the class file it is in and the
    /// method it is there, with its annotations. `None` for one whose method cannot be said
    /// (a property without a getter, a builtin).
    pub fn callable_anns(&self, package: &str, name: &str) -> Arc<[Option<TopAnns>]> {
        let none: Arc<[Option<TopAnns>]> = Arc::from(Vec::new());
        if !self.has_package(package) {
            return none;
        }
        let cell = self.package(package);
        let Some(data) = cell.get() else { return none };
        let Some(slot) = data.names.get(name) else { return none };
        let start = std::time::Instant::now();
        // The class files of the parts concerned, each read once.
        let mut files: Vec<(u32, Option<Vec<u8>>)> = Vec::new();
        let mut out = Vec::with_capacity(slot.decls.len());
        for (part, decl) in slot.decls.iter().filter(|(_, d)| d.kind != kotlin_metadata::DeclKind::Alias) {
            let facade = data.part_names.get(*part as usize).and_then(|n| n.as_deref());
            let found = (|| {
                let facade = facade?;
                let (callable, sig) = data.parts[*part as usize].part().callable_jvm(decl, true).ok()?;
                if !files.iter().any(|(p, _)| p == part) {
                    let bytes = self.find(facade.as_bytes()).and_then(|(archive, at)| self.read(archive, at).ok());
                    files.push((*part, bytes));
                }
                let bytes = files.iter().find(|(p, _)| p == part)?.1.as_ref()?;
                let class_file = ClassFile::parse(bytes).ok()?;
                let raw = class_file.annotated_members().ok()?;
                let member = kept(kotlin_member(&raw, &callable, sig.as_ref())?);
                Some(TopAnns { facade: facade.into(), file: class_file.class_annotations().ok()?, member })
            })();
            out.push(found);
        }
        self.stat_nanos.fetch_add(start.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
        Arc::from(out)
    }

    /// The annotations on `package` itself: those of its `package-info` class, in the first
    /// archive that has one.
    pub fn package_anns(&self, package: &str) -> Arc<[Ann]> {
        let dir = super::slashed(package);
        let h = super::hash(&dir);
        let mut wanted = dir;
        if !wanted.is_empty() {
            wanted.push(b'/');
        }
        wanted.extend_from_slice(b"package-info.class");
        for layer in self.layers() {
            for a in layer.with_package(h) {
                let a = &layer.archives[a];
                let Some(at) = a.zip.entries().find(|(_, name)| name.strip_prefix(a.prefix) == Some(&wanted[..])).map(|(at, _)| at) else { continue };
                let anns = self.read(a, at).ok().and_then(|bytes| ClassFile::parse(&bytes).and_then(|f| f.class_annotations()).ok());
                return Arc::from(anns.unwrap_or_default());
            }
        }
        Arc::from(Vec::new())
    }
}
