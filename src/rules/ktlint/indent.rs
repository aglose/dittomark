//! `standard:indent` (`IndentationRule`, with `StringTemplateIndenter`), check mode.
//!
//! ktlint walks the compiler's tree, every leaf included, and keeps a stack of indent contexts.
//! A context runs from one node to another and says how far the lines inside it are indented:
//! its own indent (`nodeIndent`) plus an indent for the children, with another for the first
//! child and the last (a closing brace or parenthesis). Entering a node of one of some forty
//! element types opens one or more contexts; leaving the node a context ends at (or an ancestor
//! of that node) closes it. A context's children are indented only once a line break has been
//! seen inside it (`activated`): contexts opened on the same line share one level.
//!
//! Every white space with a line break is then checked against the context on top of the stack:
//! the indent after its last line break must be that context's. White space before a comment at
//! the start of a line, before a block comment of several lines, and before a raw string at the
//! start of a line is not checked. In check mode the tree is never changed, so each line is
//! reported against the file as it is (`Unexpected indentation (n) (should be m)`, at the first
//! character of the line's indent), with `Unexpected tab character(s)` or `Unexpected space
//! character(s)` first when the indent is not made of the configured character.
//!
//! The closing quotes of a raw string followed by `.trimIndent()` or `.trimMargin()` are checked
//! by `StringTemplateIndenter` against the indent in force where the string starts.
//!
//! The port follows the decompiled rule method by method; the functions here carry the names of
//! ktlint's, and the tree is [`super::psi_ast`], which mirrors the compiler's. ktlint skips a
//! node (both its hooks) when the node starts inside the range of a `@Suppress` for this rule,
//! and so does this.
//!
//! `.editorconfig`: `indent_size` (`unset` turns the rule off), `indent_style`,
//! `ktlint_code_style` and `ij_kotlin_indent_before_arrow_on_new_line`.

use super::fix::Edit;
use super::psi_ast::{self, et, Ast};
use super::{CodeStyle, EcView, Suppressions};
use crate::editorconfig::Props;
use crate::rules::prelude::*;
use std::collections::HashMap;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

const ID: &str = "standard:indent";

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!(ID)
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        let ec = super::props(out);
        if ec.indent_size() <= 0 {
            return;
        }
        let ast = psi_ast::build(f);
        let sup = Some(Suppressions::of(f, Some(ec.props))).filter(|s| !s.hints.is_empty());
        if let Some(run) = run_indent(f, &ast, ec, sup.as_ref(), false) {
            for (off, msg) in run.found {
                out.ktlint(off, msg);
            }
        }
    }
}

pub(super) fn fix_indent(f: &KtFile, props: &Props, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let ec = EcView { props };
    if ec.indent_size() <= 0 {
        return;
    }
    let ast = psi_ast::build(f);
    let sup = (!supp.hints.is_empty()).then_some(supp);
    if let Some(run) = run_indent(f, &ast, ec, sup, true) {
        edits.extend(run.edits);
    }
}

fn run_indent<'a, 'f>(f: &'a KtFile<'f>, ast: &'a Ast, ec: EcView<'_>, sup: Option<&Suppressions>, fix: bool) -> Option<Run<'a, 'f>> {
    // `IndentConfig.disabled`: the rule stops before the first node.
    let size = ec.indent_size();
    if size <= 0 {
        return None;
    }
    let tab = ec.get("indent_style").is_some_and(|v| v.eq_ignore_ascii_case("tab"));
    let style = ec.code_style();
    let arrow = ec.bool("ij_kotlin_indent_before_arrow_on_new_line", false);
    let mut buf: Vec<u8> = Vec::with_capacity(4096);
    // The indent strings every file uses: one level, a space, six spaces.
    let unit = if tab {
        buf.push(b'\t');
        S(0, 1)
    } else {
        buf.resize(size as usize, b' ');
        S(0, size as u32)
    };
    let at = buf.len() as u32;
    buf.extend_from_slice(b"      ");
    let mut run = Run {
        f,
        a: ast,
        found: Vec::new(),
        edits: Vec::new(),
        ws_override: HashMap::new(),
        fix,
        official: style == CodeStyle::KtlintOfficial,
        android: style == CodeStyle::AndroidStudio,
        tab,
        arrow,
        unit,
        space: S(at, 1),
        six: S(at, 6),
        stack: Vec::with_capacity(64),
        buf,
    };
    let n = ast.len();
    for id in 0..n {
        let skip = |x: u32| sup.is_some_and(|s| s.suppressed(ast.n[x as usize].start, ID));
        if !skip(id) && run.before(id).is_none() {
            // ktlint's rule threw here (a `!!` or a `require`): the engine then reports an
            // internal error for the file and none of the rule's findings.
            return None;
        }
        if ast.is_leaf(id) {
            let mut x = id;
            loop {
                if !skip(x) {
                    run.after(x, id);
                }
                if ast.n[x as usize].next != psi_ast::NONE {
                    break;
                }
                match ast.parent(x) {
                    Some(p) => x = p,
                    None => break,
                }
            }
        }
    }
    Some(run)
}

/// An indent string: a range of the run's buffer.
#[derive(Clone, Copy)]
struct S(u32, u32);

const EMPTY: S = S(0, 0);

/// `IndentContext`.
struct Ctx {
    from: u32,
    to: u32,
    node_indent: S,
    first_child_indent: S,
    child_indent: S,
    last_child_indent: S,
    activated: bool,
    /// The indent of the context once activated (its own and its children's), when it has been
    /// asked for.
    indent: Option<S>,
}

/// The arguments of `startIndentContext` that have defaults.
#[derive(Default)]
struct O {
    to: Option<u32>,
    node_indent: Option<S>,
    child: Option<S>,
    first: Option<S>,
    last: Option<S>,
    activated: bool,
}

struct Run<'a, 'f> {
    f: &'a KtFile<'f>,
    a: &'a Ast,
    /// What the rule emitted: reported when the walk ends without a failure.
    found: Vec<(u32, String)>,
    edits: Vec<Edit>,
    ws_override: HashMap<u32, Vec<u8>>,
    fix: bool,
    official: bool,
    android: bool,
    tab: bool,
    /// `ij_kotlin_indent_before_arrow_on_new_line`.
    arrow: bool,
    /// `indentConfig.indent`.
    unit: S,
    space: S,
    six: S,
    stack: Vec<Ctx>,
    buf: Vec<u8>,
}

/// Kotlin's `Char.isWhitespace()`.
fn kotlin_ws(c: char) -> bool {
    matches!(c, '\u{9}'..='\u{D}' | '\u{1C}'..='\u{1F}' | ' ' | '\u{A0}' | '\u{1680}' | '\u{2000}'..='\u{200A}' | '\u{2028}' | '\u{2029}' | '\u{202F}' | '\u{205F}' | '\u{3000}')
}

/// The length of the leading white space of a line, in bytes (`indexOfFirst { !it.isWhitespace() }`).
fn leading_ws(text: &[u8]) -> usize {
    let s = String::from_utf8_lossy(text);
    let mut n = 0;
    for c in s.chars() {
        if !kotlin_ws(c) {
            break;
        }
        n += c.len_utf8();
    }
    n.min(text.len())
}

/// The length of a text in UTF-16 units (`textLength`).
fn utf16_len(text: &[u8]) -> usize {
    text.iter().map(|&b| ((b & 0xC0) != 0x80) as usize + (b >= 0xF0) as usize).sum()
}

impl Run<'_, '_> {
    #[inline]
    fn s(&self, x: S) -> &[u8] {
        &self.buf[x.0 as usize..(x.0 + x.1) as usize]
    }

    fn concat(&mut self, x: S, y: S) -> S {
        if y.1 == 0 {
            return x;
        }
        if x.1 == 0 {
            return y;
        }
        let at = self.buf.len() as u32;
        self.buf.extend_from_within(x.0 as usize..(x.0 + x.1) as usize);
        self.buf.extend_from_within(y.0 as usize..(y.0 + y.1) as usize);
        S(at, x.1 + y.1)
    }

    fn lit(&mut self, bytes: &[u8]) -> S {
        let at = self.buf.len() as u32;
        self.buf.extend_from_slice(bytes);
        S(at, bytes.len() as u32)
    }

    fn spaces(&mut self, n: usize) -> S {
        let at = self.buf.len() as u32;
        self.buf.resize(self.buf.len() + n, b' ');
        S(at, n as u32)
    }

    #[inline]
    fn text(&self, n: u32) -> &[u8] {
        &self.f.src[self.a.n[n as usize].start as usize..self.a.n[n as usize].end as usize]
    }

    #[inline]
    fn ws_text(&self, n: u32) -> &[u8] {
        self.ws_override.get(&n).map(Vec::as_slice).unwrap_or_else(|| self.text(n))
    }

    fn emit(&mut self, off: u32, msg: impl Into<String>) {
        self.found.push((off, msg.into()));
    }

    /// `currentIndent()`: the indent of the context on top (`IndentContext.indent()`).
    fn current_indent(&mut self) -> Option<S> {
        let top = self.stack.last()?;
        if !top.activated {
            return Some(top.node_indent);
        }
        if let Some(s) = top.indent {
            return Some(s);
        }
        let (n, c) = (top.node_indent, top.child_indent);
        let s = self.concat(n, c);
        self.stack.last_mut()?.indent = Some(s);
        Some(s)
    }

    /// `startIndentContext`.
    fn start(&mut self, from: u32, o: O) -> Option<()> {
        let to = o.to.unwrap_or_else(|| self.a.last_leaf(from));
        let node_indent = match o.node_indent {
            Some(s) => s,
            None => self.current_indent()?,
        };
        let child = o.child.unwrap_or(self.unit);
        let first = o.first.unwrap_or(child);
        let last = o.last.unwrap_or(child);
        self.stack.push(Ctx { from, to, node_indent, first_child_indent: first, child_indent: child, last_child_indent: last, activated: o.activated, indent: None });
        Some(())
    }

    /// A context from `from` to `to`, and the code leaf before `from`
    /// (`startIndentContext(…).prevCodeLeaf()`).
    fn start_to(&mut self, from: u32, to: u32) -> Option<u32> {
        self.start(from, O { to: Some(to), ..O::default() })?;
        self.a.prev_code_leaf(from)
    }

    // --- beforeVisitChildNodes -------------------------------------------------------------

    fn before(&mut self, node: u32) -> Option<()> {
        let a = self.a;
        let f = self.f;
        let ty = a.ty(node);
        if ty == et::FILE {
            if let Some(l) = a.next_leaf(node).filter(|&l| a.is_white_space(l) && !a.text(f, l).contains(&b'\n')) {
                if self.fix {
                    self.edits.push(Edit { start: a.n[l as usize].start as usize, end: a.n[l as usize].end as usize, replacement: String::new() });
                    self.ws_override.insert(l, Vec::new());
                } else {
                    self.emit(a.n[node as usize].start, "Unexpected indentation");
                }
            }
            // `startNoIndentZone`.
            self.stack.push(Ctx { from: node, to: a.last_leaf(node), node_indent: EMPTY, first_child_indent: EMPTY, child_indent: EMPTY, last_child_indent: EMPTY, activated: true, indent: None });
        }
        if ty == et::WHITE_SPACE {
            if !a.text(f, node).contains(&b'\n') {
                return Some(());
            }
            if let Some(top) = self.stack.last_mut() {
                top.activated = true;
            }
            return self.visit_new_line_indentation(node);
        }
        if ty == et::TOKEN {
            // A leaf of no type the rule names.
            return Some(());
        }
        let official = self.official;
        let parent_ty = a.ty_of(a.parent(node));
        if matches!(ty, et::CONTEXT_RECEIVER_LIST | et::LONG_STRING_TEMPLATE_ENTRY | et::STRING_TEMPLATE | et::VALUE_ARGUMENT_LIST) {
            return self.start(node, O { last: Some(EMPTY), ..O::default() });
        }
        if (ty == et::SUPER_TYPE_LIST && !self.is_preceded_by_comment(node)) || (a.is_part_of_comment(node) && a.ty_of(a.next_code_sibling(node)) == Some(et::SUPER_TYPE_LIST)) {
            if official {
                let super_type_list = if a.is_part_of_comment(node) { a.next_code_leaf(node)? } else { node };
                if self.is_part_of_class_with_a_multiline_primary_constructor(super_type_list) {
                    return self.start(node, O { activated: true, ..O::default() });
                }
            }
            return Some(());
        }
        match ty {
            et::VALUE_ARGUMENT => {
                if official || self.android {
                    self.start(node, O { last: Some(EMPTY), ..O::default() })?;
                }
            }
            et::SECONDARY_CONSTRUCTOR => self.visit_secondary_constructor(node)?,
            et::PARENTHESIZED => {
                if official {
                    self.start(node, O { last: Some(EMPTY), ..O::default() })?;
                } else if a.ty_of(a.parent(node).and_then(|p| a.parent(p))) != Some(et::IF) {
                    self.start(node, O::default())?;
                }
            }
            et::TYPE_ARGUMENT_LIST | et::TYPE_PARAMETER_LIST => {
                if official {
                    self.start(node, O { last: Some(EMPTY), ..O::default() })?;
                } else {
                    self.start(node, O::default())?;
                }
            }
            et::BINARY_WITH_TYPE | et::USER_TYPE | et::IS_EXPRESSION | et::PREFIX_EXPRESSION | et::POSTFIX_EXPRESSION => self.start(node, O::default())?,
            et::DELEGATED_SUPER_TYPE_ENTRY | et::ANNOTATED_EXPRESSION | et::TYPE_REFERENCE => self.start(node, O { child: Some(EMPTY), ..O::default() })?,
            et::IF => self.visit_if(node)?,
            et::LBRACE => self.visit_lbrace(node)?,
            et::VALUE_PARAMETER_LIST if parent_ty != Some(et::FUNCTION_LITERAL) => self.start(node, O { last: Some(EMPTY), ..O::default() })?,
            et::LPAR if a.ty_of(a.next_code_sibling(node)) == Some(et::CONDITION) => self.visit_lpar_before_condition(node)?,
            et::VALUE_PARAMETER => self.visit_value_parameter(node)?,
            et::FUN => self.visit_fun(node)?,
            et::CLASS => self.visit_class(node)?,
            et::OBJECT_DECLARATION => self.visit_object_declaration(node)?,
            et::BINARY_EXPRESSION => self.visit_binary_expression(node)?,
            et::DOT_QUALIFIED_EXPRESSION | et::SAFE_ACCESS_EXPRESSION => {
                let grand_ty = a.ty_of(a.parent(node).and_then(|p| a.parent(p)));
                if official && ty == et::DOT_QUALIFIED_EXPRESSION && parent_ty == Some(et::ARRAY_ACCESS_EXPRESSION) && grand_ty == Some(et::CALL_EXPRESSION) {
                    // (ktlint's issue 1540.)
                    let p = a.parent(node)?;
                    let g = a.parent(p)?;
                    self.start(p, O { to: Some(a.last_leaf(g)), ..O::default() })?;
                } else if self.is_elvis_operator(a.prev_code_sibling(node)) {
                    self.start(node, O::default())?;
                } else if matches!(parent_ty, Some(et::DOT_QUALIFIED_EXPRESSION) | Some(et::SAFE_ACCESS_EXPRESSION)) {
                    // A chain on one level: the outermost expression opened the context.
                } else {
                    self.start(node, O::default())?;
                }
            }
            et::IDENTIFIER if parent_ty == Some(et::PROPERTY) => {
                // `visitIdentifierInProperty`.
                let to = a.last_leaf(a.parent(node)?);
                self.start(node, O { to: Some(to), ..O::default() })?;
            }
            et::LITERAL_STRING_TEMPLATE_ENTRY if a.ty_of(a.next_code_sibling(node)) == Some(et::CLOSING_QUOTE) => self.visit_white_space_before_closing_quote(node)?,
            et::WHEN => self.visit_when(node)?,
            et::WHEN_ENTRY => self.visit_when_entry(node)?,
            et::WHERE_KEYWORD if a.ty_of(a.next_code_sibling(node)) == Some(et::TYPE_CONSTRAINT_LIST) => self.visit_where_keyword_before_type_constraint_list(node)?,
            et::KDOC => {
                // `visitKdoc`.
                if let Some(from) = a.child(node, et::KDOC_START).and_then(|s| a.next_leaf(s)) {
                    self.start(from, O { to: Some(a.last_leaf(node)), child: Some(self.space), ..O::default() })?;
                }
            }
            et::PROPERTY_ACCESSOR | et::TYPEALIAS => {
                // `visitPropertyAccessor`.
                let mut next_to = a.last_leaf(node);
                if let Some(eq) = a.child(node, et::EQ) {
                    next_to = self.start_to(eq, a.last_leaf(node))?;
                }
                self.start(node, O { to: Some(next_to), child: Some(EMPTY), ..O::default() })?;
            }
            et::FOR | et::WHILE => {
                // `visitConditionalLoop`.
                if let Some(body) = a.child(node, et::BODY) {
                    if a.ty_of(a.next_code_leaf(body)) != Some(et::LBRACE) {
                        self.start(body, O { to: Some(a.last_leaf(node)), ..O::default() })?;
                    }
                }
                if let Some(c) = a.child(node, et::CONDITION) {
                    self.start(c, O::default())?;
                }
            }
            et::LBRACKET => {
                // `visitLBracket`.
                if let Some(p) = a.parent(node).filter(|&p| a.ty(p) != et::ANNOTATION) {
                    if let Some(rbracket) = a.child(p, et::RBRACKET) {
                        self.start(node, O { to: Some(rbracket), first: Some(EMPTY), last: Some(EMPTY), ..O::default() })?;
                    }
                }
            }
            et::NULLABLE_TYPE => {
                // `visitNullableType`.
                let mut next_to = a.last_leaf(node);
                if let Some(rpar) = a.child(node, et::RPAR) {
                    self.start(rpar, O { to: Some(next_to), child: Some(EMPTY), ..O::default() })?;
                    next_to = a.prev_code_leaf(rpar)?;
                }
                self.start(node, O { to: Some(next_to), ..O::default() })?;
            }
            et::DESTRUCTURING_DECLARATION => {
                // `visitDestructuringDeclaration`.
                let mut next_to = a.last_leaf(node);
                if let Some(eq) = a.child(node, et::EQ) {
                    next_to = self.start_to(eq, next_to)?;
                }
                if a.child(node, et::RPAR).is_some() {
                    self.start(node, O { to: Some(next_to), last: Some(EMPTY), ..O::default() })?;
                }
            }
            et::TRY => {
                // `visitTryCatchFinally`.
                let mut next_to = a.last_leaf(node);
                for part in [et::FINALLY, et::CATCH] {
                    if let Some(x) = a.child(node, part) {
                        self.start(x, O { to: Some(next_to), child: Some(EMPTY), ..O::default() })?;
                        next_to = a.prev_code_leaf(x)?;
                    }
                }
                self.start(node, O { to: Some(next_to), last: Some(EMPTY), ..O::default() })?;
            }
            _ => {}
        }
        Some(())
    }

    fn is_part_of_class_with_a_multiline_primary_constructor(&self, node: u32) -> bool {
        let a = self.a;
        a.parent(node).filter(|&p| a.ty(p) == et::CLASS).and_then(|c| a.child(c, et::PRIMARY_CONSTRUCTOR)).is_some_and(|pc| self.text(pc).contains(&b'\n'))
    }

    fn visit_secondary_constructor(&mut self, node: u32) -> Option<()> {
        let a = self.a;
        if let Some(call) = a.child(node, et::CONSTRUCTOR_DELEGATION_CALL) {
            let from = self.skip_leading_whitespace_comments_and_annotations(node);
            self.start(call, O::default())?;
            let next_to = a.prev_code_leaf(call)?;
            // Leading annotations and comments are indented as the constructor itself.
            if Some(from) != a.next_leaf(node) {
                self.start(node, O { to: Some(next_to), child: Some(EMPTY), ..O::default() })?;
            }
        }
        Some(())
    }

    fn visit_if(&mut self, node: u32) -> Option<()> {
        let a = self.a;
        let mut next_to = a.last_leaf(node);
        if let Some(e) = a.child(node, et::ELSE) {
            next_to = self.start_to(e, next_to)?;
        }
        if let Some(after_then) = a.child(node, et::THEN).map(|t| a.last_leaf(t)).and_then(|l| a.next_leaf(l)) {
            self.start(after_then, O { to: Some(next_to), child: Some(EMPTY), ..O::default() })?;
            next_to = a.prev_code_leaf(after_then)?;
        }
        if let Some(after_condition) = a.child(node, et::RPAR).and_then(|r| a.next_code_leaf(r)) {
            next_to = self.start_to(after_condition, next_to)?;
        }
        self.start(node, O { to: Some(next_to), last: Some(EMPTY), ..O::default() })
    }

    fn visit_lbrace(&mut self, node: u32) -> Option<()> {
        let a = self.a;
        // The outer context; a brace without its closing brace makes ktlint throw.
        let mut s = a.next(node);
        let rbrace = loop {
            match s {
                Some(x) if a.ty(x) == et::RBRACE => break x,
                Some(x) => s = a.next(x),
                None => return None,
            }
        };
        self.start(node, O { to: Some(rbrace), first: Some(EMPTY), last: Some(EMPTY), ..O::default() })?;
        // The inner contexts, in reverse order.
        if let Some(arrow) = a.parent(node).filter(|&p| a.ty(p) == et::FUNCTION_LITERAL).and_then(|p| a.child(p, et::ARROW)) {
            self.start(arrow, O { to: Some(rbrace), last: Some(EMPTY), ..O::default() })?;
            let to = a.prev_code_leaf(arrow)?;
            let child = self.calculate_indent_of_function_literal_parameters(arrow);
            self.start(node, O { to: Some(to), child: Some(child), ..O::default() })?;
        }
        Some(())
    }

    /// The parameters of a lambda: after a line break one level (two outside the official code
    /// style); else, in a call, aligned with the first parameter, which ktlint computes as the
    /// length of the line up to the brace plus two.
    fn calculate_indent_of_function_literal_parameters(&mut self, arrow: u32) -> S {
        let a = self.a;
        let twice = |r: &mut Self| {
            let u = r.unit;
            r.concat(u, u)
        };
        if self.is_first_parameter_of_function_literal_preceded_by_new_line(arrow) {
            return if self.official { self.unit } else { twice(self) };
        }
        let in_call = a.find_parent(arrow, et::CALL_EXPRESSION).is_some();
        match a.parent(arrow) {
            Some(literal) if in_call => {
                let n = utf16_len(&self.f.src[self.line_start(literal) as usize..a.n[literal as usize].start as usize]) + 2;
                self.spaces(n)
            }
            _ => twice(self),
        }
    }

    /// Where the leaves before `node` up to the last white space with a line break begin: the
    /// end of that white space (the start of the file if there is none).
    fn line_start(&self, node: u32) -> u32 {
        let a = self.a;
        let mut l = a.prev_leaf(node);
        while let Some(x) = l {
            if a.is_white_space_with_newline(self.f, x) {
                return a.n[x as usize].end;
            }
            l = a.prev_leaf(x);
        }
        a.n[0].start
    }

    fn is_first_parameter_of_function_literal_preceded_by_new_line(&self, arrow: u32) -> bool {
        let a = self.a;
        let Some(list) = a.find_parent(arrow, et::FUNCTION_LITERAL).and_then(|l| a.child(l, et::VALUE_PARAMETER_LIST)) else { return false };
        let mut s = a.prev(list);
        while let Some(x) = s {
            if self.text(x).contains(&b'\n') {
                return true;
            }
            s = a.prev(x);
        }
        false
    }

    fn visit_lpar_before_condition(&mut self, node: u32) -> Option<()> {
        let a = self.a;
        let from = a.next_leaf(node)?;
        let to = a.last_leaf(a.next_code_sibling(node)?);
        let cur = self.current_indent()?;
        let unit = self.unit;
        let node_indent = self.concat(cur, unit);
        self.start(from, O { to: Some(to), node_indent: Some(node_indent), child: Some(EMPTY), ..O::default() })
    }

    fn visit_value_parameter(&mut self, node: u32) -> Option<()> {
        let a = self.a;
        let mut next_to = a.last_leaf(node);
        if let Some(eq) = a.child(node, et::EQ) {
            next_to = self.start_to(eq, next_to)?;
        }
        if self.official {
            if let Some(colon) = a.child(node, et::COLON) {
                next_to = self.start_to(colon, next_to)?;
            }
        }
        let from = self.skip_leading_whitespace_comments_and_annotations(node);
        let after_newline = {
            let mut s = a.prev(node);
            loop {
                match s {
                    Some(x) if a.is_white_space_with_newline(self.f, x) => break true,
                    Some(x) => s = a.prev(x),
                    None => break false,
                }
            }
        };
        if Some(from) != a.first_child(node) && !after_newline && a.parent(node).and_then(|p| a.child(p, et::VALUE_PARAMETER)) == Some(node) {
            // The first parameter, on the line of the opening parenthesis, with annotations or
            // comments before its code.
            self.start(from, O { to: Some(next_to), ..O::default() })?;
            // (`fromASTNode.prevLeaf { !it.isWhiteSpace }!!`.)
            let mut l = a.prev_leaf_any(from);
            while let Some(x) = l {
                if !a.is_white_space(x) {
                    break;
                }
                l = a.prev_leaf_any(x);
            }
            l?;
            Some(())
        } else {
            self.start(node, O { to: Some(next_to), child: Some(EMPTY), ..O::default() })
        }
    }

    fn visit_fun(&mut self, node: u32) -> Option<()> {
        let a = self.a;
        let mut next_to = a.last_leaf(node);
        if let Some(x) = a.child(node, et::EQ).or_else(|| a.child(node, et::BLOCK)) {
            next_to = self.start_to(x, next_to)?;
        }
        if let Some(w) = a.child(node, et::WHERE_KEYWORD) {
            let list = a.next_code_sibling(w).filter(|&l| a.ty(l) == et::TYPE_CONSTRAINT_LIST)?;
            let from = self.get_preceding_leading_comments_and_whitespaces(w);
            // The constraints line up under `where`, relative to the function's own indent.
            let column = self.column_of(w);
            let own = self.indent_without_newline_prefix(node).len();
            let child = self.spaces(column.saturating_sub(own));
            self.start(from, O { to: Some(a.last_leaf(list)), child: Some(child), ..O::default() })?;
            next_to = a.prev_code_leaf(from)?;
        }
        if let Some(ty) = a.child(node, et::TYPE_REFERENCE) {
            let from = self.get_preceding_leading_comments_and_whitespaces(ty);
            next_to = self.start_to(from, next_to)?;
        }
        self.start(node, O { to: Some(next_to), child: Some(EMPTY), ..O::default() })
    }

    /// 0-based column of `node`, accounting for indentation rewrites in `ws_override`.
    fn column_of(&self, node: u32) -> usize {
        let a = self.a;
        let mut l = a.prev_leaf(node);
        while let Some(x) = l {
            if a.is_white_space_with_newline(self.f, x) {
                let t = self.ws_text(x);
                let nl = t.iter().rposition(|&b| b == b'\n').unwrap_or(0);
                let ws_tail = utf16_len(&t[nl + 1..]);
                let rest = utf16_len(&self.f.src[a.n[x as usize].end as usize..a.n[node as usize].start as usize]);
                return ws_tail + rest;
            }
            l = a.prev_leaf(x);
        }
        utf16_len(&self.f.src[a.n[0].start as usize..a.n[node as usize].start as usize])
    }

    /// `indentWithoutNewlinePrefix`: the indent of the nearest white space with a line break
    /// before the node.
    fn indent_without_newline_prefix(&self, node: u32) -> &[u8] {
        let a = self.a;
        let mut l = a.prev_leaf(node);
        while let Some(x) = l {
            if a.is_white_space_with_newline(self.f, x) {
                let t = self.ws_text(x);
                let nl = t.iter().rposition(|&b| b == b'\n').unwrap_or(0);
                return &t[nl + 1..];
            }
            l = a.prev_leaf(x);
        }
        b""
    }

    fn visit_class(&mut self, node: u32) -> Option<()> {
        let a = self.a;
        let mut next_to = a.last_leaf(node);
        if let Some(w) = a.child(node, et::WHERE_KEYWORD) {
            let list = a.next_code_sibling(w).filter(|&l| a.ty(l) == et::TYPE_CONSTRAINT_LIST)?;
            let from = self.get_preceding_leading_comments_and_whitespaces(w);
            next_to = self.start_to(from, a.last_leaf(list))?;
        }
        let primary = a.child(node, et::PRIMARY_CONSTRUCTOR);
        let constructor_keyword = primary.and_then(|p| a.child(p, et::CONSTRUCTOR_KEYWORD)).is_some();
        match primary {
            Some(p) if self.official && constructor_keyword => {
                // The supertype list is indented with the primary constructor.
                let from = self.get_preceding_leading_comments_and_whitespaces(p);
                next_to = self.start_to(from, next_to)?;
            }
            _ => {
                if let Some(list) = a.child(node, et::SUPER_TYPE_LIST) {
                    let from = self.get_preceding_leading_comments_and_whitespaces(list);
                    next_to = self.start_to(from, a.last_leaf(list))?;
                }
            }
        }
        self.start(node, O { to: Some(next_to), child: Some(EMPTY), ..O::default() })
    }

    fn visit_object_declaration(&mut self, node: u32) -> Option<()> {
        let a = self.a;
        let mut next_to = a.last_leaf(node);
        if let Some(list) = a.child(node, et::SUPER_TYPE_LIST) {
            let from = self.get_preceding_leading_comments_and_whitespaces(list);
            next_to = self.start_to(from, a.last_leaf(list))?;
        }
        self.start(node, O { to: Some(next_to), child: Some(EMPTY), ..O::default() })
    }

    fn visit_binary_expression(&mut self, node: u32) -> Option<()> {
        let a = self.a;
        if self.is_part_of_binary_expression_wrapped_in_condition(node) {
            // The operands of a condition share the indent of whatever is around the binary
            // expressions.
            let (node_indent, child) = self.stack.iter().rev().find(|c| a.ty(c.from) != et::BINARY_EXPRESSION).map(|c| (c.node_indent, c.child_indent))?;
            let operation = a.child(node, et::OPERATION_REFERENCE)?;
            self.start(operation, O { to: Some(a.last_leaf(node)), node_indent: Some(node_indent), child: Some(child), ..O::default() })?;
            self.start(a.first_child(node)?, O::default())
        } else if a.ty_of(a.parent(node)) != Some(et::BINARY_EXPRESSION) || a.child(node, et::OPERATION_REFERENCE).and_then(|o| a.first_child(o)).map(|l| a.ty(l)) == Some(et::ELVIS) {
            self.start(node, O::default())
        } else {
            Some(())
        }
    }

    fn is_part_of_binary_expression_wrapped_in_condition(&self, node: u32) -> bool {
        let a = self.a;
        let mut last = None;
        let mut p = a.parent(node);
        while let Some(x) = p {
            if !matches!(a.ty(x), et::BINARY_EXPRESSION | et::CONDITION) {
                break;
            }
            last = Some(x);
            p = a.parent(x);
        }
        a.ty_of(last) == Some(et::CONDITION)
    }

    fn is_elvis_operator(&self, node: Option<u32>) -> bool {
        let a = self.a;
        node.is_some_and(|n| a.ty(n) == et::OPERATION_REFERENCE && a.ty_of(a.first_child(n)) == Some(et::ELVIS))
    }

    fn visit_when(&mut self, node: u32) -> Option<()> {
        let a = self.a;
        let mut next_to = a.last_leaf(node);
        if let Some(lpar) = a.child(node, et::LPAR) {
            let rpar = a.child(node, et::RPAR)?;
            self.start(lpar, O { to: Some(rpar), last: Some(EMPTY), ..O::default() })?;
            next_to = a.prev_code_leaf(lpar)?;
        }
        self.start(node, O { to: Some(next_to), ..O::default() })
    }

    fn visit_when_entry(&mut self, node: u32) -> Option<()> {
        let a = self.a;
        let Some(arrow) = a.child(node, et::ARROW) else { return Some(()) };
        // The sibling before the arrow, comments aside.
        let mut prev = a.prev(arrow);
        while let Some(x) = prev {
            if !a.is_part_of_comment(x) {
                break;
            }
            prev = a.prev(x);
        }
        match prev.filter(|&p| self.arrow && a.is_white_space_with_newline(self.f, p)) {
            Some(before_arrow) => {
                if a.ty_of(a.next_code_sibling(arrow)) == Some(et::BLOCK) && !self.official {
                    let unit = self.unit;
                    self.start(before_arrow, O { to: Some(a.last_leaf(node)), child: Some(EMPTY), first: Some(unit), ..O::default() })
                } else {
                    self.start(a.next_leaf(arrow)?, O { to: Some(a.last_leaf(node)), ..O::default() })?;
                    let to = a.prev_leaf(before_arrow)?;
                    self.start(node, O { to: Some(to), child: Some(EMPTY), ..O::default() })
                }
            }
            None => {
                self.start(a.next_leaf(arrow)?, O { to: Some(a.last_leaf(node)), ..O::default() })?;
                self.start(node, O { to: Some(arrow), child: Some(EMPTY), ..O::default() })
            }
        }
    }

    fn visit_where_keyword_before_type_constraint_list(&mut self, node: u32) -> Option<()> {
        let a = self.a;
        // `where` on the line of what comes before it: the lines after it are continuations.
        if a.prev_leaf(node).is_some_and(|p| !a.is_white_space_with_newline(self.f, p)) {
            let top = self.stack.last_mut()?;
            top.activated = true;
        }
        let to = a.last_leaf(a.next_code_sibling(node)?);
        let six = self.six;
        self.start(node, O { to: Some(to), child: Some(six), ..O::default() })
    }

    fn skip_leading_whitespace_comments_and_annotations(&self, node: u32) -> u32 {
        let a = self.a;
        if let Some(modifiers) = a.child(node, et::MODIFIER_LIST) {
            let found = a.children(modifiers).find(|&c| a.is_code(c) && a.ty(c) != et::ANNOTATION_ENTRY).or_else(|| a.next_code_sibling(modifiers));
            if let Some(x) = found {
                return x;
            }
        }
        a.children(node).find(|&c| a.is_code(c)).unwrap_or(node)
    }

    fn get_preceding_leading_comments_and_whitespaces(&self, node: u32) -> u32 {
        let a = self.a;
        let mut from = node;
        while let Some(p) = a.prev_leaf(from) {
            if !(a.is_white_space(p) || a.is_part_of_comment(p)) {
                break;
            }
            from = p;
        }
        from
    }

    fn is_preceded_by_comment(&self, node: u32) -> bool {
        let a = self.a;
        let mut s = a.prev(node);
        while let Some(x) = s {
            if !a.is_white_space(x) {
                return a.is_part_of_comment(x);
            }
            s = a.prev(x);
        }
        false
    }

    // --- afterVisitChildNodes --------------------------------------------------------------

    /// `last` is the last leaf inside `node` (the leaf just visited): ids are in document order,
    /// so the nodes inside `node` are those after it up to `last`.
    fn after(&mut self, node: u32, last: u32) {
        while let Some(top) = self.stack.last() {
            if top.to == node || (node < top.to && top.to <= last) {
                self.stack.pop();
            } else {
                break;
            }
        }
    }

    // --- visitNewLineIndentation -----------------------------------------------------------

    fn visit_new_line_indentation(&mut self, node: u32) -> Option<()> {
        let a = self.a;
        if self.ignore_indent(node) {
            return Some(());
        }
        let f = self.f;
        let text = a.text(f, node);
        let nl = text.iter().rposition(|&b| b == b'\n').unwrap_or(0);
        let node_indent = &text[nl + 1..];
        let off = a.n[node as usize].end - node_indent.len() as u32;
        if !self.fix {
            // `normalizedIndent`: in check mode the indent stays as it is.
            if self.tab {
                let acceptable = self.acceptable_trailing_spaces(node, node_indent);
                let without = &node_indent[..node_indent.len() - acceptable];
                if without.contains(&b' ') {
                    self.emit(off, "Unexpected space character(s)");
                }
            } else if node_indent.contains(&b'\t') {
                self.emit(off, "Unexpected tab character(s)");
            }
        }
        // `expectedIndent`.
        let top = self.stack.last()?;
        let next = a.next_leaf(node);
        let first = a.first_leaf(top.from);
        let adjusted = if node == first || next == Some(first) {
            top.first_child_indent
        } else if node == top.to || next == Some(top.to) {
            top.last_child_indent
        } else {
            top.child_indent
        };
        let (base, extra) = (self.s(top.node_indent), self.s(adjusted));
        if self.fix {
            let mut want = Vec::with_capacity(base.len() + extra.len());
            want.extend_from_slice(base);
            want.extend_from_slice(extra);
            if node_indent != want.as_slice() {
                let repl = String::from_utf8_lossy(&want).into_owned();
                self.edits.push(Edit { start: off as usize, end: a.n[node as usize].end as usize, replacement: repl });
                let mut new_ws = Vec::with_capacity(nl + 1 + want.len());
                new_ws.extend_from_slice(&text[..=nl]);
                new_ws.extend_from_slice(&want);
                self.ws_override.insert(node, new_ws);
            }
            return Some(());
        }
        let expected = base.len() + extra.len();
        if !(node_indent.len() == expected && node_indent.starts_with(base) && node_indent.ends_with(extra)) {
            let msg = format!("Unexpected indentation ({}) (should be {})", node_indent.len(), expected);
            self.emit(off, msg);
        }
        Some(())
    }

    fn ignore_indent(&self, node: u32) -> bool {
        let a = self.a;
        let next = a.next_leaf(node);
        let at_line_start = self.text(node).ends_with(b"\n");
        // A raw string at the start of a line stays there.
        if at_line_start && next.is_some_and(|n| a.ty(n) == et::OPEN_QUOTE && self.text(n) == b"\"\"\"") {
            return true;
        }
        if let Some(comment) = next.filter(|&n| a.is_part_of_comment(n)) {
            // A comment at the start of a line, and a block comment of several lines.
            if at_line_start {
                return true;
            }
            if a.ty(comment) == et::BLOCK_COMMENT && self.text(comment).contains(&b'\n') {
                return true;
            }
        }
        false
    }

    /// The spaces a tab indent may end in: one before a doc comment's asterisk or end. (ktlint
    /// also lists six before a type constraint, but asks the leaf after the white space for
    /// that type, which no leaf has.) The number of bytes of `node_indent` they take.
    fn acceptable_trailing_spaces(&self, node: u32, node_indent: &[u8]) -> usize {
        let a = self.a;
        match a.ty_of(a.next_leaf(node)) {
            Some(et::KDOC_LEADING_ASTERISK) | Some(et::KDOC_END) if node_indent.ends_with(b" ") => 1,
            _ => 0,
        }
    }

    // --- StringTemplateIndenter ------------------------------------------------------------

    /// `visitWhiteSpaceBeforeClosingQuote`: `node` is the last entry of a string template, a
    /// literal one.
    fn visit_white_space_before_closing_quote(&mut self, entry: u32) -> Option<()> {
        let a = self.a;
        let expected = self.current_indent()?;
        let node = a.parent(entry)?;
        if a.ty(node) != et::STRING_TEMPLATE {
            return None;
        }
        if !(self.is_followed_by(node, b"trimIndent()") || self.is_followed_by(node, b"trimMargin()")) {
            return Some(());
        }
        // `isMultiLine`.
        if !a.children(node).any(|c| a.ty(c) == et::LITERAL_STRING_TEMPLATE_ENTRY && self.text(c) == b"\n") {
            return Some(());
        }
        if self.contains_mixed_indentation_characters(node) {
            if !self.fix {
                self.emit(a.n[node as usize].start, "Indentation of multiline string should not contain both tab(s) and space(s)");
            }
            return Some(());
        }
        let prev = a.prev_leaf(node);
        // A raw string that is returned, or is a function's body expression on the line of the
        // `=`, is indented from that line in the official code style.
        let returned = a.ty_of(a.prev_code_leaf(node)) == Some(et::RETURN_KEYWORD);
        let body_expression = || {
            (!prev.is_some_and(|p| a.is_white_space(p)) || prev.is_some_and(|p| self.text(p) == b" "))
                && a.prev_code_leaf(node).filter(|&l| a.ty(l) == et::EQ).and_then(|l| a.parent(l)).map(|p| a.ty(p)) == Some(et::FUN)
        };
        let corrected: S = if self.official && (returned || body_expression()) {
            let own = self.indent_without_newline_prefix(node).to_vec();
            let own = self.lit(&own);
            let unit = self.unit;
            self.concat(own, unit)
        } else if prev.is_some_and(|p| self.text(p) == b"\n") {
            // Opening quotes at the start of a line: the closing quotes as well.
            EMPTY
        } else {
            expected
        };
        let mut reports: Vec<(u32, u32, u32, bool)> = Vec::new();
        for c in a.children(node) {
            // `isIndentBeforeClosingQuote`.
            let text = self.text(c);
            let blank = leading_ws(text) == text.len();
            if !(a.ty(c) == et::CLOSING_QUOTE || (blank && a.ty_of(a.next_code_sibling(c)) == Some(et::CLOSING_QUOTE))) {
                continue;
            }
            if !a.prev_leaf(c).is_some_and(|p| self.text(p) == b"\n") {
                continue;
            }
            // `splitIndentAt(text, text.length).first`.
            let actual: &[u8] = if text == b"\n" { b"" } else { &text[..leading_ws(text)] };
            if actual != self.s(corrected) {
                reports.push((a.n[c as usize].start, a.n[c as usize].end, c, text == b"\n"));
            }
        }
        if self.fix {
            let corr = String::from_utf8_lossy(self.s(corrected)).into_owned();
            for (start, end, c, is_nl) in reports {
                if a.ty(c) == et::CLOSING_QUOTE {
                    self.edits.push(Edit { start: start as usize, end: start as usize, replacement: corr.clone() });
                } else if is_nl {
                    self.edits.push(Edit { start: end as usize, end: end as usize, replacement: corr.clone() });
                } else {
                    self.edits.push(Edit { start: start as usize, end: end as usize, replacement: corr.clone() });
                }
            }
        } else {
            for (off, _, _, _) in reports {
                self.emit(off, "Unexpected indent of multiline string closing quotes");
            }
        }
        Some(())
    }

    /// Whether the sibling after the string, dots aside, is exactly the call `call`.
    fn is_followed_by(&self, node: u32, call: &[u8]) -> bool {
        let a = self.a;
        let mut s = a.next(node);
        while let Some(x) = s {
            if a.ty(x) != et::DOT {
                return a.ty(x) == et::CALL_EXPRESSION && self.text(x) == call;
            }
            s = a.next(x);
        }
        false
    }

    /// Whether the lines of a raw string are indented with more than one kind of character,
    /// within the indent they share.
    fn contains_mixed_indentation_characters(&self, node: u32) -> bool {
        let text = self.text(node);
        let lines: Vec<&[u8]> = text
            .split(|&b| b == b'\n')
            .filter(|l| !l.starts_with(b"\"\"\"") && !l.ends_with(b"\"\"\"") && leading_ws(l) != l.len())
            .collect();
        // The shared indent, in characters (white space characters are one UTF-16 unit each).
        let chars = |l: &[u8]| String::from_utf8_lossy(&l[..leading_ws(l)]).chars().count();
        let prefix = lines.iter().map(|l| chars(l)).min().unwrap_or(0);
        let mut seen: Option<char> = None;
        for l in &lines {
            let ws = String::from_utf8_lossy(&l[..leading_ws(l)]).into_owned();
            for c in ws.chars().take(prefix) {
                match seen {
                    None => seen = Some(c),
                    Some(s) if s != c => return true,
                    _ => {}
                }
            }
        }
        false
    }
}
