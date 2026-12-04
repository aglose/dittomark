//! lint's `BidirectionalTextDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/BidirectionalTextDetector.kt`.
//! Issues:
//! - BidiSpoofing: Bidirectional text spoofing (kotlin-syntactic)
//!
//! lint looks at every comment of a Java or Kotlin file (`UFile.allCommentsInFile`) and at every
//! string literal UAST visits, and reports one whose text leaves a bidirectional embedding,
//! override or isolate open at its end (or before a line break). Ported for Kotlin; Java sources
//! are not parsed by lintel.
//!
//! What lint sees, and so what this port reproduces:
//! - Comments: line and block comments; not KDoc (a `KDoc` is not among `allCommentsInFile`).
//! - Strings: each `ULiteralExpression` of Kotlin UAST is one *token* of a string template, not
//!   the whole template: the lexer cuts the literal text at every line break, `"` and `\` of a raw
//!   string and at every lone `$`, so `"""a<LRI>` / `b"""` (a line break between) are two literals. Each is reported at its
//!   own start.
//! - Annotation arguments on a member or top-level property are visited only when the annotation
//!   lands on the JVM field or an accessor (`UElementVisitor.visitField` revisits only the
//!   annotations with no use site or `@property:`, and then only as `UAnnotation`s, not their
//!   arguments). Which of the two an annotation with no use site lands on depends on its
//!   declaration's `@Target`, which is not in the source; those are left out.
//! - UAST visits some code twice (see [`uast_visits`]), and lint reports it twice.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static BIDI_SPOOFING: RuleMeta = RuleMeta {
    id: "BidiSpoofing",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&BIDI_SPOOFING];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::StringTemplate]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let (s, e) = f.span(n);
        // Every character the check counts is U+202A..U+202E or U+2066..U+2069: E2 80/81 xx.
        if !f.src[s as usize..e as usize].contains(&0xE2) {
            return;
        }
        // Rebuild the lexer's literal tokens (each one a literal of its own in UAST): a line
        // break, `"` and `\` of a raw string and a lone `$` are tokens of their own; escapes and
        // templates end a token.
        let mut pieces: Vec<u32> = Vec::new();
        let mut run: Option<usize> = None;
        let flush = |run: &mut Option<usize>, end: usize, pieces: &mut Vec<u32>| {
            if let Some(start) = run.take() {
                if unterminated(&f.src[start..end]) {
                    pieces.push(start as u32);
                }
            }
        };
        for c in f.tree.children(n) {
            let (cs, ce) = f.span(c);
            let (cs, ce) = (cs as usize, ce as usize);
            match f.tree.k(c) {
                K::LiteralStringEntry => {
                    for i in cs..ce {
                        if matches!(f.src[i], b'\n' | b'\r' | b'"' | b'\\' | b'$') {
                            flush(&mut run, i, &mut pieces);
                        } else if run.is_none() {
                            run = Some(i);
                        }
                    }
                }
                K::ShortTemplateEntry => {
                    flush(&mut run, cs, &mut pieces);
                    // lintel's lexer takes every byte >= 0x80 for an identifier character; the
                    // Kotlin lexer ends `$name` at the first character that is not a letter, digit
                    // or `_`, and what follows is literal text (a lone `$` if no name follows),
                    // running on into the next literal.
                    let rest = kotlin_template_name_end(&f.src[cs..ce]);
                    if cs + rest < ce {
                        run = Some(cs + rest);
                    }
                }
                _ => flush(&mut run, cs, &mut pieces),
            }
        }
        let last_end = f.tree.last_child(n).map_or(0, |c| f.span(c).1 as usize);
        flush(&mut run, last_end, &mut pieces);
        if pieces.is_empty() || !visited(f, n) {
            return;
        }
        let times = uast_visits(f, n);
        for off in pieces {
            for _ in 0..times {
                out.report(&BIDI_SPOOFING, n, off, "String contains misleading Unicode bidirectional text");
            }
        }
    }

    fn wants_kt_file(&self) -> bool {
        true
    }

    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        for c in &f.lexed.comments {
            if c.kind == CommentKind::KDoc {
                continue;
            }
            let mut text = &f.src[c.start as usize..c.end as usize];
            // lint reads the file with its line breaks made `\n`: a line comment's trailing `\r`
            // is not part of its text.
            if c.kind == CommentKind::Line && text.last() == Some(&b'\r') {
                text = &text[..text.len() - 1];
            }
            if text.contains(&0xE2) && unterminated(text) {
                let node = comment_owner(f, c.start);
                out.report(&BIDI_SPOOFING, node, c.start, "Comment contains misleading Unicode bidirectional text");
            }
        }
    }
}

/// The length of `$name` as the Kotlin lexer reads it in a template entry (`$` and a name of
/// letters, digits and `_` starting with a letter or `_`), or 1 for a lone `$`.
fn kotlin_template_name_end(text: &[u8]) -> usize {
    let Ok(s) = std::str::from_utf8(text) else { return text.len() };
    let mut chars = s.char_indices().skip(1);
    match chars.next() {
        Some((_, '`')) => return text.len(),
        Some((_, c)) if c == '_' || java::is_letter(c) => {}
        _ => return 1,
    }
    for (i, c) in chars {
        if !(c == '_' || java::is_letter(c) || java::is_digit(c)) {
            return i;
        }
    }
    text.len()
}

/// `containsUnterminatedBidiSegment`, over UTF-8.
fn unterminated(s: &[u8]) -> bool {
    let (mut embedding, mut isolate) = (0u32, 0u32);
    let mut i = 0;
    while i < s.len() {
        let b = s[i];
        match b {
            b'\n' | b'\r' | 0x0B | 0x0C => {
                embedding = 0;
                isolate = 0;
            }
            // U+0085 NEL
            0xC2 if s.get(i + 1) == Some(&0x85) => {
                embedding = 0;
                isolate = 0;
                i += 1;
            }
            0xE2 if i + 2 < s.len() => {
                match (s[i + 1], s[i + 2]) {
                    // LS, PS
                    (0x80, 0xA8) | (0x80, 0xA9) => {
                        embedding = 0;
                        isolate = 0;
                    }
                    // LRE, RLE, LRO, RLO
                    (0x80, 0xAA) | (0x80, 0xAB) | (0x80, 0xAD) | (0x80, 0xAE) => embedding += 1,
                    // PDF
                    (0x80, 0xAC) => embedding = embedding.saturating_sub(1),
                    // LRI, RLI, FSI
                    (0x81, 0xA6) | (0x81, 0xA7) | (0x81, 0xA8) => isolate += 1,
                    // PDI
                    (0x81, 0xA9) => isolate = isolate.saturating_sub(1),
                    _ => {}
                }
                i += 2;
            }
            _ => {}
        }
        i += 1;
    }
    embedding + isolate > 0
}

/// The innermost node whose span holds a comment, for suppression (`u32::MAX` at the top).
fn comment_owner(f: &KtFile, off: u32) -> u32 {
    let mut n = 0u32;
    if f.tree.len() == 0 {
        return u32::MAX;
    }
    'down: loop {
        for c in f.tree.children(n) {
            let (s, e) = f.span(c);
            if s <= off && off < e {
                n = c;
                continue 'down;
            }
        }
        return n;
    }
}

/// Whether UAST visits the string literals under `n` at all. Strings in a type's annotations and
/// in a value class's `init` blocks are not in the UAST tree; arguments of an annotation on a member or top-level property are visited
/// only when the annotation lands on the field or an accessor.
fn visited(f: &KtFile, n: u32) -> bool {
    // The outermost annotation entry (or `@[…]` group) the node is in.
    let mut ann = None;
    let mut p = f.tree.parent_of(n);
    while let Some(a) = p {
        match f.tree.k(a) {
            K::AnnotationEntry | K::Annotation => ann = Some(a),
            K::TypeReference if ann.is_some() => return false,
            _ => {}
        }
        p = f.tree.parent_of(a);
    }
    let Some(ann) = ann else {
        // The `init` blocks of a value class are not in UAST.
        let init = f.tree.ancestor(n, &[K::ClassInitializer]);
        let class = init.and_then(|i| f.tree.parent_of(i)).and_then(|b| f.tree.parent_of(b));
        return !class.is_some_and(|c| f.tree.k(c) == K::Class && f.has_modifier(c, Soft::Value));
    };
    let Some(list) = f.tree.parent_of(ann) else { return true };
    if f.tree.k(list) != K::ModifierList {
        // A file annotation, an annotated expression.
        return true;
    }
    let Some(decl) = f.tree.parent_of(list) else { return true };
    let target = use_site(f, ann);
    match f.tree.k(decl) {
        K::TypeAlias | K::TypeParameter => false,
        K::Property if !is_local(f, decl) => {
            // `@field:`, `@get:`, `@set:`, `@setparam:`, `@delegate:` land on a JVM member that
            // UAST visits; `@property:` does not, and with no use site it depends on the
            // annotation class's `@Target`.
            matches!(target, Some(Soft::Field | Soft::Get | Soft::Set | Soft::Setparam | Soft::Delegate))
        }
        K::ValueParameter => target != Some(Soft::Property),
        _ => true,
    }
}

/// The use-site target of an annotation entry or `@[…]` group: `field` of `@field:Ann`.
fn use_site(f: &KtFile, ann: u32) -> Option<Soft> {
    let r = f.tok_range(ann);
    if r.end - r.start < 3 || f.tok(r.start).kind != T::At {
        return None;
    }
    let name = f.tok(r.start + 1);
    if f.tok(r.start + 2).kind != T::Colon {
        return None;
    }
    match name.soft() {
        s @ (Soft::Field | Soft::Get | Soft::Set | Soft::Setparam | Soft::Delegate | Soft::Property | Soft::Param | Soft::File | Soft::Receiver) => Some(s),
        _ => None,
    }
}

/// How many times lint's UAST walk visits the code at `n`. Kotlin UAST hands some source twice:
/// - the default value of a primary constructor's `val`/`var` parameter (once as the
///   parameter's default, once as the property's initializer), except in value and annotation
///   classes;
/// - the superclass constructor call and the `init` blocks of a class whose primary constructor
///   has parameters that all have defaults: the JVM class gets a second, parameterless
///   constructor, and UAST gives each constructor the same body. Not for a private constructor,
///   an inner, sealed, enum, annotation, value or `expect` class, nor with `@JvmOverloads`
///   (whose overloads lint skips);
/// - the superclass constructor call of an object literal.
///
/// Every finding of a check that walks UAST is made as many times.
pub(super) fn uast_visits(f: &KtFile, n: u32) -> u32 {
    let mut times = 1;
    let mut child = n;
    let mut p = f.tree.parent_of(n);
    while let Some(a) = p {
        match f.tree.k(a) {
            K::ValueParameter => {
                // In the default value (not the annotations, name or type)?
                if !matches!(f.tree.k(child), K::ModifierList | K::Name | K::TypeReference)
                    && (f.own_token(a, T::Val).is_some() || f.own_token(a, T::Var).is_some())
                {
                    if let Some(class) = f.tree.parent_of(a).and_then(|l| f.tree.parent_of(l)).filter(|&c| f.tree.k(c) == K::PrimaryConstructor).and_then(|c| f.tree.parent_of(c)) {
                        if !f.has_modifier(class, Soft::Value) && !f.has_modifier(class, Soft::Annotation) && !f.has_modifier(class, Soft::Expect) {
                            times *= 2;
                        }
                    }
                }
            }
            K::ClassInitializer => {
                if let Some(class) = f.tree.parent_of(a).and_then(|b| f.tree.parent_of(b)) {
                    if f.tree.k(class) == K::Class && has_no_arg_twin(f, class) {
                        times *= 2;
                    }
                }
            }
            K::SuperTypeCallEntry if f.tree.k(child) == K::ValueArgumentList => {
                if let Some(decl) = f.tree.parent_of(a).and_then(|l| f.tree.parent_of(l)) {
                    match f.tree.k(decl) {
                        K::Class if has_no_arg_twin(f, decl) => times *= 2,
                        K::ObjectDeclaration if f.tree.parent_of(decl).is_some_and(|l| f.tree.k(l) == K::ObjectLiteral) => times *= 2,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        child = a;
        p = f.tree.parent_of(a);
    }
    times
}

/// Whether the JVM class has a parameterless constructor beside the primary one, made because
/// every parameter of the primary constructor has a default value.
fn has_no_arg_twin(f: &KtFile, class: u32) -> bool {
    let Some(ctor) = f.tree.child(class, K::PrimaryConstructor) else { return false };
    let Some(params) = f.tree.child(ctor, K::ValueParameterList) else { return false };
    let mut any = false;
    for p in f.tree.children(params) {
        if f.tree.k(p) != K::ValueParameter {
            continue;
        }
        any = true;
        if f.own_token(p, T::Eq).is_none() {
            return false;
        }
    }
    if !any || f.has_modifier(ctor, Soft::Private) || f.has_annotation(ctor, &[b"JvmOverloads"]) {
        return false;
    }
    !(f.has_modifier(class, Soft::Inner)
        || f.has_modifier(class, Soft::Sealed)
        || f.has_modifier(class, Soft::Enum)
        || f.has_modifier(class, Soft::Annotation)
        || f.has_modifier(class, Soft::Value)
        || f.has_modifier(class, Soft::Expect)
        || f.own_token(class, T::Interface).is_some())
}
