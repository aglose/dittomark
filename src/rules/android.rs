//! What Android means by a resource, a folder configuration and a reference; what a Kotlin file
//! imports; and the facts every project check shares.
//!
//! lintel has no compiler and no classpath. Where lint resolves a call to its declaration, a
//! lintel check goes by what the file itself says: its package, its imports, the names it uses.
//! `refers_to` is that question; a check built on it is right wherever the code is written the
//! usual way (imported, unqualified or fully qualified), and says so in its notes where it is not.

use crate::kotlin::{KtFile, K, T};
use crate::project::{class_flags, core, res_flags};
use crate::rules::{Sink, XmlKind, CORE};
use crate::xml::XmlFile;

// --- resource folders -------------------------------------------------------------------------

/// The type and configuration of a resource folder name: `values-es-rMX` is (`values`, `es-rMX`).
pub fn split_folder(folder: &str) -> (&str, &str) {
    match folder.find('-') {
        Some(i) => (&folder[..i], &folder[i + 1..]),
        None => (folder, ""),
    }
}

/// The locale of a folder configuration, as lint names it: `es`, `es-rMX`, `b+sr+Latn`; `None`
/// when the configuration has no language qualifier (`night`, `v21`, `land`).
pub fn locale_of(config: &str) -> Option<&str> {
    if config.is_empty() {
        return None;
    }
    if let Some(rest) = config.strip_prefix("b+") {
        let end = rest.find('-').map(|i| i + 2).unwrap_or(config.len());
        return Some(&config[..end]);
    }
    let mut parts = config.split('-');
    let mut first = parts.next()?;
    let mut start = 0;
    // An optional mobile country/network code comes before the language.
    while first.starts_with("mcc") || first.starts_with("mnc") {
        start += first.len() + 1;
        first = parts.next()?;
    }
    // `car` is a UI mode, not a language; every other two- or three-letter qualifier is one.
    let is_lang = (first.len() == 2 || first.len() == 3) && first.bytes().all(|b| b.is_ascii_lowercase()) && first != "car";
    if !is_lang {
        return None;
    }
    let mut end = start + first.len();
    if let Some(region) = parts.next() {
        let b = region.as_bytes();
        if b.len() == 3 && b[0] == b'r' && b[1..].iter().all(|c| c.is_ascii_uppercase()) {
            end += 1 + region.len();
        }
    }
    Some(&config[start..end])
}

/// The language of a locale: `es` of `es-rMX`, `sr` of `b+sr+Latn`.
pub fn language_of(locale: &str) -> &str {
    if let Some(rest) = locale.strip_prefix("b+") {
        return rest.split('+').next().unwrap_or(rest);
    }
    locale.split('-').next().unwrap_or(locale)
}

/// The resource type a folder holds (`drawable` for `drawable-hdpi`), as lint's `ResourceFolderType`
/// names it.
pub fn xml_kind_of(folder_type: &str) -> XmlKind {
    match folder_type {
        "layout" => XmlKind::Layout,
        "values" => XmlKind::Values,
        "drawable" => XmlKind::Drawable,
        "mipmap" => XmlKind::Mipmap,
        "menu" => XmlKind::Menu,
        "xml" => XmlKind::Xml,
        "navigation" => XmlKind::Navigation,
        "color" => XmlKind::Color,
        "anim" => XmlKind::Anim,
        "animator" => XmlKind::Animator,
        "transition" => XmlKind::Transition,
        "font" => XmlKind::Font,
        "raw" => XmlKind::Raw,
        _ => XmlKind::Other,
    }
}

/// The resource type an element of a values file defines (`string-array` defines an `array`),
/// or `None` for elements that define nothing (`eat-comment`, `public`, `skip`).
pub fn value_type<'a>(f: &XmlFile<'a>, e: u32) -> Option<&'a [u8]> {
    let name = f.name(e);
    Some(match name {
        b"string" | b"plurals" | b"color" | b"dimen" | b"bool" | b"integer" | b"style" | b"attr" | b"id" | b"drawable" | b"fraction" | b"font"
        | b"layout" | b"menu" | b"anim" | b"animator" | b"mipmap" | b"raw" | b"xml" | b"transition" | b"interpolator" | b"navigation" => name,
        b"string-array" | b"integer-array" | b"array" => b"array",
        b"declare-styleable" => b"styleable",
        b"item" => f.attr_str(e, b"type")?,
        _ => return None,
    })
}

// --- resource references ----------------------------------------------------------------------

/// A reference to a resource as written in XML: `@string/app_name`, `@+id/title`,
/// `@android:color/white`, `?attr/colorPrimary`, `?colorPrimary`, `?android:attr/textColor`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResRef<'a> {
    /// `?…`: a theme attribute.
    pub theme: bool,
    /// `@+…`: creates the id if it does not exist.
    pub create: bool,
    /// The package before the colon (`android`), or empty.
    pub package: &'a [u8],
    pub ty: &'a [u8],
    pub name: &'a [u8],
}

impl ResRef<'_> {
    pub fn is_framework(&self) -> bool {
        self.package == b"android"
    }
}

pub fn parse_ref(v: &[u8]) -> Option<ResRef<'_>> {
    let (theme, rest) = match v.first()? {
        b'@' => (false, &v[1..]),
        b'?' => (true, &v[1..]),
        _ => return None,
    };
    if rest == b"null" || rest == b"empty" || rest.is_empty() || rest[0] == b'{' {
        return None;
    }
    let (create, rest) = match rest.first() {
        Some(b'+') => (true, &rest[1..]),
        _ => (false, rest),
    };
    // A leading `*` asks for a private framework resource.
    let rest = rest.strip_prefix(b"*").unwrap_or(rest);
    let (package, rest) = match rest.iter().position(|&b| b == b':') {
        Some(i) => (&rest[..i], &rest[i + 1..]),
        None => (&rest[..0], rest),
    };
    match rest.iter().position(|&b| b == b'/') {
        Some(i) => {
            let (ty, name) = (&rest[..i], &rest[i + 1..]);
            if ty.is_empty() || name.is_empty() {
                return None;
            }
            Some(ResRef { theme, create, package, ty, name })
        }
        // `?colorPrimary` is `?attr/colorPrimary`.
        None if theme => Some(ResRef { theme, create, package, ty: b"attr", name: rest }),
        None => None,
    }
}

/// A resource name as it appears as a field of `R`: `.`, `-` and `:` become `_`.
pub fn field_name(name: &[u8]) -> std::borrow::Cow<'_, [u8]> {
    if name.iter().any(|&b| b == b'.' || b == b'-' || b == b':') {
        std::borrow::Cow::Owned(name.iter().map(|&b| if b == b'.' || b == b'-' || b == b':' { b'_' } else { b }).collect())
    } else {
        std::borrow::Cow::Borrowed(name)
    }
}

// --- what a Kotlin file imports ---------------------------------------------------------------

/// The file's package name (empty if it declares none).
pub fn package_name<'a>(f: &KtFile<'a>) -> &'a [u8] {
    let Some(p) = f.tree.child(0, K::PackageDirective) else { return b"" };
    let r = f.tok_range(p);
    if r.len() < 2 {
        return b"";
    }
    let first = f.tok(r.start + 1);
    let last = f.tok(r.end - 1);
    &f.src[first.start as usize..last.end as usize]
}

#[derive(Clone, Copy, Debug)]
pub struct Import<'a> {
    pub node: u32,
    /// The imported name without `import`, `.*` or alias: `android.util.Log`.
    pub path: &'a [u8],
    pub alias: Option<&'a [u8]>,
    /// `import a.b.*`.
    pub star: bool,
}

impl<'a> Import<'a> {
    /// The last segment of the path: `Log` of `android.util.Log`.
    pub fn last(&self) -> &'a [u8] {
        match self.path.iter().rposition(|&b| b == b'.') {
            Some(i) => &self.path[i + 1..],
            None => self.path,
        }
    }

    /// The name the import brings into the file: its alias, else its last segment.
    pub fn local_name(&self) -> &'a [u8] {
        self.alias.unwrap_or_else(|| self.last())
    }
}

pub fn imports<'a, 'f>(f: &'f KtFile<'a>) -> impl Iterator<Item = Import<'a>> + 'f {
    let list = f.tree.child(0, K::ImportList);
    let range = match list {
        Some(l) => f.tree.descendants(l),
        None => 0..0,
    };
    let src: &'a [u8] = f.src;
    range.filter(move |&n| f.tree.k(n) == K::ImportDirective).filter_map(move |n| {
        let r = f.tok_range(n);
        // import a . b . C [. *] [as D]
        let mut i = r.start + 1;
        if i >= r.end {
            return None;
        }
        let start = f.tok(i).start;
        let mut end = f.tok(i).end;
        let mut star = false;
        let mut alias = None;
        i += 1;
        while i < r.end {
            let t = f.tok(i);
            match t.kind {
                T::Dot => {}
                T::Mul => star = true,
                T::As => {
                    if i + 1 < r.end {
                        alias = Some(f.tok_text(i + 1));
                    }
                    break;
                }
                _ => end = t.end,
            }
            i += 1;
        }
        Some(Import { node: n, path: &src[start as usize..end as usize], alias, star })
    })
}

/// The fully qualified name an unqualified name stands for, going by the file's explicit imports.
pub fn imported<'a>(f: &KtFile<'a>, simple: &[u8]) -> Option<&'a [u8]> {
    imports(f).find(|i| !i.star && i.local_name() == simple).map(|i| i.path)
}

/// Whether the unqualified name `simple`, used in this file, can be the declaration with the
/// fully qualified name `fq` (`android.util.Log`): the file imports exactly that (under that
/// name or as an alias), or imports its package with a `*`, or is itself in that package. An
/// explicit import of the same simple name from elsewhere rules it out.
pub fn refers_to(f: &KtFile, simple: &[u8], fq: &str) -> bool {
    let fq = fq.as_bytes();
    let (pkg, last) = match fq.iter().rposition(|&b| b == b'.') {
        Some(i) => (&fq[..i], &fq[i + 1..]),
        None => (&fq[..0], fq),
    };
    let mut star = false;
    for i in imports(f) {
        if i.star {
            star |= i.path == pkg && simple == last;
        } else if i.local_name() == simple {
            return i.path == fq;
        }
    }
    if simple != last {
        return false;
    }
    star || package_name(f) == pkg
}

/// Whether the file imports this fully qualified name, by name or through a `*` import of its
/// package.
pub fn has_import(f: &KtFile, fq: &str) -> bool {
    let fq = fq.as_bytes();
    let pkg = match fq.iter().rposition(|&b| b == b'.') {
        Some(i) => &fq[..i],
        None => &fq[..0],
    };
    imports(f).any(|i| if i.star { i.path == pkg } else { i.path == fq })
}

/// Whether any import of the file starts with this package prefix (`androidx.compose.`).
pub fn imports_from(f: &KtFile, prefix: &str) -> bool {
    imports(f).any(|i| i.path.starts_with(prefix.as_bytes()))
}

// --- the shared facts -------------------------------------------------------------------------

/// The quantity bit of a `<plurals>` item, for `res_flags::QUANTITY_SHIFT`.
pub fn quantity_bit(q: &[u8]) -> u64 {
    let i = match q {
        b"zero" => 0,
        b"one" => 1,
        b"two" => 2,
        b"few" => 3,
        b"many" => 4,
        b"other" => 5,
        _ => return 0,
    };
    1 << (res_flags::QUANTITY_SHIFT + i)
}

pub const QUANTITIES: [&str; 6] = ["zero", "one", "two", "few", "many", "other"];

/// The resources an XML file defines and uses.
pub(crate) fn collect_xml(f: &XmlFile, out: &mut Sink) {
    let (folder_type, config) = split_folder(f.folder());
    let in_res = f.kind != XmlKind::Manifest;
    if in_res && f.kind != XmlKind::Values {
        // The file itself is a resource.
        out.fact_as(CORE, core::RES_DEF, u32::MAX, 0, folder_type.as_bytes(), f.stem().as_bytes(), config.as_bytes(), res_flags::FILE);
    }
    let values = f.kind == XmlKind::Values;
    for e in f.elems() {
        let el = f.elem(e);
        if values && el.depth == 1 {
            if let (Some(ty), Some(name)) = (value_type(f, e), f.attr(e, b"name")) {
                let mut flags = 0;
                if f.attr_str(e, b"translatable") == Some(b"false") {
                    flags |= res_flags::NOT_TRANSLATABLE;
                }
                if ty == b"plurals" {
                    for item in f.children(e) {
                        if let Some(q) = f.attr_str(item, b"quantity") {
                            flags |= quantity_bit(q);
                        }
                    }
                }
                out.fact_as(CORE, core::RES_DEF, e, name.name_start, ty, f.attr_value(name), config.as_bytes(), flags);
                if ty == b"styleable" {
                    for item in f.children(e) {
                        if f.name(item) == b"attr" {
                            if let Some(n) = f.attr(item, b"name") {
                                let v = f.attr_value(n);
                                if !v.starts_with(b"android:") {
                                    out.fact_as(CORE, core::RES_DEF, item, n.name_start, b"attr", v, config.as_bytes(), 0);
                                }
                            }
                        }
                    }
                }
                if ty == b"style" {
                    if let Some(parent) = f.attr_str(e, b"parent") {
                        let p = parent.strip_prefix(b"@style/").unwrap_or(parent);
                        if !p.is_empty() && !p.starts_with(b"@") && !p.starts_with(b"android:") && !p.starts_with(b"?") {
                            out.fact_as(CORE, core::RES_REF, e, el.start, b"style", p, b"", 0);
                        }
                    }
                }
            }
        }
        for a in f.attrs(e) {
            let v = f.attr_value(a);
            if v.len() > 1 && (v[0] == b'@' || v[0] == b'?') {
                if let Some(r) = parse_ref(v) {
                    if r.create {
                        out.fact_as(CORE, core::RES_DEF, e, a.name_start, r.ty, r.name, config.as_bytes(), res_flags::INLINE_ID);
                    } else {
                        out.fact_as(CORE, core::RES_REF, e, a.value_start, r.ty, r.name, b"", r.is_framework() as u64);
                    }
                }
            }
        }
        if !el.has_child_elems && el.content_end > el.open_end {
            let t = f.text(e);
            if t.len() > 1 && (t[0] == b'@' || t[0] == b'?') {
                if let Some(r) = parse_ref(t) {
                    out.fact_as(CORE, core::RES_REF, e, el.open_end, r.ty, r.name, b"", r.is_framework() as u64);
                }
            }
        }
    }
}

/// The resources a Kotlin file uses, the names it mentions after a dot, and the classes it
/// declares.
pub(crate) fn collect_kt(f: &KtFile, out: &mut Sink) {
    let toks = f.toks();
    let n = toks.len();
    let mut i = 1;
    while i < n {
        let t = toks[i];
        if t.kind == T::Ident && toks[i - 1].kind == T::Dot {
            let text = t.text(f.src);
            out.mention(text);
            // R . type . name
            if i >= 4 && toks[i - 2].kind == T::Ident && toks[i - 3].kind == T::Dot && toks[i - 4].kind == T::Ident && toks[i - 4].text(f.src) == b"R" {
                let framework = i >= 6 && toks[i - 5].kind == T::Dot && toks[i - 6].text(f.src) == b"android";
                out.fact_as(CORE, core::RES_REF, u32::MAX, toks[i - 4].start, toks[i - 2].text(f.src), text, b"", framework as u64);
            }
        }
        i += 1;
    }
    let tree = f.tree;
    let pkg = package_name(f);
    let mut fq: Vec<u8> = Vec::new();
    let mut supers: Vec<u8> = Vec::new();
    for c in 0..tree.len() {
        let k = tree.k(c);
        if k != K::Class && k != K::ObjectDeclaration {
            continue;
        }
        let Some(name) = f.name(c) else { continue };
        // The names of the classes around it, outermost first; none if it is local to a function.
        let mut outer: [u32; 8] = [0; 8];
        let mut depth = 0;
        let mut local = false;
        let mut p = tree.parent_of(c);
        while let Some(a) = p {
            match tree.k(a) {
                K::Class | K::ObjectDeclaration => {
                    if depth < outer.len() {
                        outer[depth] = a;
                        depth += 1;
                    }
                }
                K::ClassBody | K::File => {}
                _ => {
                    local = true;
                    break;
                }
            }
            p = tree.parent_of(a);
        }
        if local {
            continue;
        }
        fq.clear();
        fq.extend_from_slice(pkg);
        for &o in outer[..depth].iter().rev() {
            if !fq.is_empty() {
                fq.push(b'.');
            }
            fq.extend_from_slice(f.name(o).unwrap_or(b"Companion"));
        }
        if !fq.is_empty() {
            fq.push(b'.');
        }
        fq.extend_from_slice(name);
        supers.clear();
        if let Some(list) = tree.child(c, K::SuperTypeList) {
            for entry in tree.children(list) {
                // The last user type inside the entry's type reference names the supertype.
                let mut simple: &[u8] = b"";
                for d in tree.descendants(entry) {
                    if tree.k(d) == K::UserType {
                        // A user type's own name is its last identifier before any type arguments.
                        let r = f.tok_range(d);
                        for ti in r {
                            let tk = f.tok(ti);
                            if tk.kind == T::Lt {
                                break;
                            }
                            if tk.kind == T::Ident {
                                simple = tk.text(f.src);
                            }
                        }
                        break;
                    }
                    if matches!(tree.k(d), K::ValueArgumentList | K::TypeArgumentList) {
                        break;
                    }
                }
                if !simple.is_empty() {
                    if !supers.is_empty() {
                        supers.push(b',');
                    }
                    supers.extend_from_slice(simple);
                }
            }
        }
        let mut flags = 0;
        if k == K::ObjectDeclaration {
            flags |= class_flags::OBJECT;
        }
        if crate::rules::psi::is_interface(f, c) {
            flags |= class_flags::INTERFACE;
        }
        if f.has_modifier(c, crate::kotlin::Soft::Abstract) {
            flags |= class_flags::ABSTRACT;
        }
        if f.has_modifier(c, crate::kotlin::Soft::Private) {
            flags |= class_flags::PRIVATE;
        }
        if f.has_modifier(c, crate::kotlin::Soft::Inner) {
            flags |= class_flags::INNER;
        }
        if depth > 0 {
            flags |= class_flags::NESTED;
        }
        let off = f.name_node(c).map(|nn| f.span(nn).0).unwrap_or(f.span(c).0);
        out.fact_as(CORE, core::CLASS, c, off, &fq, name, &supers, flags);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refs() {
        let r = parse_ref(b"@string/app_name").unwrap();
        assert_eq!((r.ty, r.name, r.theme, r.create), (&b"string"[..], &b"app_name"[..], false, false));
        let r = parse_ref(b"@+id/title").unwrap();
        assert!(r.create);
        let r = parse_ref(b"@android:color/white").unwrap();
        assert!(r.is_framework());
        let r = parse_ref(b"?colorPrimary").unwrap();
        assert_eq!((r.ty, r.name, r.theme), (&b"attr"[..], &b"colorPrimary"[..], true));
        let r = parse_ref(b"?android:attr/textColor").unwrap();
        assert!(r.is_framework() && r.theme);
        assert!(parse_ref(b"@null").is_none());
        assert!(parse_ref(b"plain").is_none());
    }

    #[test]
    fn locales() {
        assert_eq!(locale_of("es"), Some("es"));
        assert_eq!(locale_of("es-rMX"), Some("es-rMX"));
        assert_eq!(locale_of("es-rMX-night"), Some("es-rMX"));
        assert_eq!(locale_of("b+sr+Latn"), Some("b+sr+Latn"));
        assert_eq!(locale_of("night"), None);
        assert_eq!(locale_of("v21"), None);
        assert_eq!(locale_of("land"), None);
        assert_eq!(locale_of("mcc310-en"), Some("en"));
        assert_eq!(language_of("es-rMX"), "es");
        assert_eq!(language_of("b+sr+Latn"), "sr");
        assert_eq!(split_folder("values-es-rMX"), ("values", "es-rMX"));
    }
}
