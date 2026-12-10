//! detekt `SpacingAfterPackageAndImports` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/SpacingAfterPackageAndImports.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "SpacingAfterPackageAndImports",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const PACKAGE_MESSAGE: &str = "There should be exactly one empty line in between the package declaration and the list of imports.";

/// What the Kotlin lexer makes a whitespace token of.
#[inline]
fn is_ws(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0c)
}

#[inline]
fn newlines(text: &[u8]) -> usize {
    text.iter().filter(|&&b| b == b'\n').count()
}

/// Where an element that ends at `end` ends in PSI once the Kotlin parser's
/// `TrailingCommentsBinder` has run: the line and block comments (not doc comments) that follow
/// it before the next line break belong to it. Imports and declarations are bound this way.
fn with_trailing_comments(f: &KtFile, mut end: u32) -> u32 {
    let comments = &f.lexed.comments;
    loop {
        let mut q = end as usize;
        while q < f.src.len() && is_ws(f.src[q]) {
            if f.src[q] == b'\n' {
                return end;
            }
            q += 1;
        }
        let i = comments.partition_point(|c| (c.start as usize) < q);
        match comments.get(i) {
            Some(c) if c.start as usize == q && c.kind != CommentKind::KDoc => end = c.end,
            _ => return end,
        }
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        let tree = f.tree;
        if tree.len() == 0 {
            return;
        }
        const FILE: u32 = 0;
        // The file starts with its annotations, package directive and import list, in that order.
        // (`KtFile.importList` is the one right after the directive: an import list further down,
        // after an error, is not the file's.)
        let (mut package, mut imports, mut next) = (None, None, None);
        for c in tree.children(FILE) {
            match tree.k(c) {
                K::FileAnnotationList => {}
                K::PackageDirective => package = Some(c),
                K::ImportList if next.is_none() => imports = Some(c),
                _ => {
                    next = Some(c);
                    break;
                }
            }
        }
        let (Some(package), Some(imports)) = (package, imports) else { return };
        // `hasPackage()`: the directive names a package. `imports.isNotEmpty()`.
        if !f.tok_range(package).any(|t| f.tok(t).kind == T::Ident) || tree.child(imports, K::ImportDirective).is_none() {
            return;
        }
        let src = f.src;
        let (imports_start, imports_end) = f.span(imports);

        // The import list's previous sibling. Whitespace: it must hold exactly two line breaks.
        // The package directive itself (`package a;import b`): detekt counts the line breaks in
        // the *directive's text*, so that is reported unless the directive spans three lines.
        // A comment touching the `import` keyword: not looked at.
        let mut ws_start = imports_start as usize;
        while ws_start > 0 && is_ws(src[ws_start - 1]) {
            ws_start -= 1;
        }
        if ws_start < imports_start as usize {
            if newlines(&src[ws_start..imports_start as usize]) != 2 {
                out.at(FILE, ws_start as u32, PACKAGE_MESSAGE);
                out.sig_span(ws_start as u32, imports_start);
            }
        } else if f.span(package).1 == imports_start && newlines(f.text(package)) != 2 {
            out.node(f, package, PACKAGE_MESSAGE);
        }

        // The import list's next sibling, if any `KtElement` follows the list at all. In PSI the
        // list ends after the comments trailing its last import on the same line.
        let end = with_trailing_comments(f, imports_end);
        let is_script = f.path.ends_with(".kts");
        let (at, node, bad, named) = if is_script {
            // A script's statements are wrapped in one `KtScript`, to which the parser binds all
            // whitespace and comments around it: it starts right where the import list ends, and
            // detekt counts the line breaks of everything that follows.
            (end, FILE, newlines(&src[end as usize..]) != 2, None)
        } else {
            let Some(next) = next else { return };
            let mut ws_end = end as usize;
            while ws_end < src.len() && is_ws(src[ws_end]) {
                ws_end += 1;
            }
            // `siblings().filterIsInstance<KtElement>().firstOrNull()` names the declaration: an
            // error element (what follows `import a.b` in `import a.b⏎}⏎class C`, or a statement
            // at the top level) is no `KtElement`, so the name is the next declaration's.
            // With none at all, nothing is checked.
            let Some(named) = tree.children(FILE).skip_while(|&c| c != next).find(|&c| tree.k(c) != K::Error) else { return };
            let named = Some(named);
            if ws_end > end as usize {
                (end, FILE, newlines(&src[end as usize..ws_end]) != 2, named)
            } else if tree.k(next) == K::Error {
                // `nextSibling` is the error element: neither whitespace nor a `KtElement`.
                return;
            } else if psi_start(f, next) == end {
                // No whitespace: the sibling is the declaration, and the line breaks counted are
                // those of the declaration's own text.
                let decl_end = with_trailing_comments(f, f.span(next).1);
                (end, next, newlines(&src[end as usize..decl_end as usize]) != 2, Some(next))
            } else {
                // A comment that belongs to nothing.
                return;
            }
        };
        if !bad {
            return;
        }
        let name: std::borrow::Cow<str> = if is_script {
            script_name(f.path).into()
        } else {
            match named.filter(|&n| matches!(tree.k(n), K::Class | K::ObjectDeclaration | K::Fun | K::Property | K::TypeAlias)).and_then(|n| f.name(n)) {
                Some(name) => String::from_utf8_lossy(name),
                None => "the declaration".into(),
            }
        };
        out.at(node, at, format!("There should be exactly one empty line in between the list of imports and the declaration of {name}."));
        if node == FILE && !is_script {
            // The whitespace after the list is the element.
            let mut ws_end = at as usize;
            while ws_end < src.len() && is_ws(src[ws_end]) {
                ws_end += 1;
            }
            out.sig_span(at, ws_end as u32);
        } else if is_script {
            // The `KtScript` is the element: a baseline names the finding by the whole script
            // after the import list.
            out.sig_span(at, src.len() as u32);
        }
    }
}

/// `KtScript.name`: the file name without its last extension, made a Java identifier (every
/// other character becomes `_`, a leading digit gets a `_` before it) and capitalized.
fn script_name(path: &str) -> String {
    let file = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    if stem.is_empty() {
        return "_".to_string();
    }
    let mut name = String::with_capacity(stem.len() + 1);
    for (i, c) in stem.chars().enumerate() {
        if i == 0 && c.is_ascii_digit() {
            name.push('_');
        }
        let ok = c.is_alphanumeric() || c == '_' || c == '$';
        let c = if ok { c } else { '_' };
        if i == 0 {
            name.push(c.to_ascii_uppercase());
        } else {
            name.push(c);
        }
    }
    name
}
