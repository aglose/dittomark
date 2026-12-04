//! The Kotlin parser: tokens in, a flat syntax tree out.
//!
//! Recursive descent, written after the Kotlin compiler's own parser so that the trees agree with
//! it wherever a rule looks. It never fails: what it cannot read becomes an `Error` node and it
//! moves on. It builds nodes in post-order (see `PNode`), which makes "wrap what I just parsed"
//! free and makes giving up on a guess (`a < b` was a comparison, not type arguments) a truncate.

use super::syntax::{PNode, K};
use super::token::{Soft, Tok, T};

#[derive(Clone, Copy)]
struct Mark {
    node: u32,
    tok: u32,
}

pub struct Parser<'a> {
    toks: &'a [Tok],
    pos: usize,
    /// Tokens at or past this index read as end of file. Lowered while parsing a receiver type,
    /// which must stop at a dot only lookahead can find.
    end: usize,
    nodes: &'a mut Vec<PNode>,
    pub errors: u32,
    depth: u32,
    /// Set while parsing the expression after `by` in a class header, where `{` opens the class
    /// body and not a lambda argument.
    no_trailing_lambda: bool,
    /// Whether a newline ends an expression here. It does in a block; it doesn't inside
    /// parentheses or brackets, where an operator may start the next line.
    newlines: bool,
}

const MAX_DEPTH: u32 = 400;

#[derive(Clone, Copy, PartialEq)]
enum Ctx {
    TopLevel,
    Member,
    Local,
}

/// Parse a file's tokens into post-order nodes. Returns the number of syntax errors.
pub fn parse(toks: &[Tok], nodes: &mut Vec<PNode>) -> u32 {
    nodes.clear();
    let mut p = Parser {
        toks,
        pos: 0,
        end: toks.len().saturating_sub(1),
        nodes,
        errors: 0,
        depth: 0,
        no_trailing_lambda: false,
        newlines: true,
    };
    p.file();
    p.errors
}

impl<'a> Parser<'a> {
    // ---- Token access ------------------------------------------------------------------------

    #[inline(always)]
    fn kind(&self) -> T {
        if self.pos < self.end {
            self.toks[self.pos].kind
        } else {
            T::Eof
        }
    }

    #[inline(always)]
    fn nth(&self, k: usize) -> T {
        self.kind_at(self.pos + k)
    }

    #[inline(always)]
    fn kind_at(&self, i: usize) -> T {
        if i < self.end {
            self.toks[i].kind
        } else {
            T::Eof
        }
    }

    #[inline(always)]
    fn soft(&self) -> Soft {
        self.soft_at(self.pos)
    }

    #[inline(always)]
    fn soft_at(&self, i: usize) -> Soft {
        if i < self.end {
            self.toks[i].soft()
        } else {
            Soft::None
        }
    }

    #[inline(always)]
    fn at(&self, k: T) -> bool {
        self.kind() == k
    }

    #[inline(always)]
    fn at_soft(&self, s: Soft) -> bool {
        self.kind() == T::Ident && self.soft() == s
    }

    /// Whether a newline separates the previous token from the current one.
    #[inline(always)]
    fn nl(&self) -> bool {
        self.newlines && self.pos < self.toks.len() && self.toks[self.pos].nl_before()
    }

    /// Enter a bracketed region: trailing lambdas are allowed again, and newlines matter or not.
    #[inline(always)]
    fn enter(&mut self, newlines: bool) -> (bool, bool) {
        let saved = (self.no_trailing_lambda, self.newlines);
        self.no_trailing_lambda = false;
        self.newlines = newlines;
        saved
    }

    #[inline(always)]
    fn leave(&mut self, saved: (bool, bool)) {
        self.no_trailing_lambda = saved.0;
        self.newlines = saved.1;
    }

    #[inline(always)]
    fn nl_at(&self, i: usize) -> bool {
        i < self.toks.len() && self.toks[i].nl_before()
    }

    /// Whether token `i` starts exactly where token `i - 1` ended.
    #[inline(always)]
    fn adjacent(&self, i: usize) -> bool {
        i > 0 && i < self.toks.len() && self.toks[i].start == self.toks[i - 1].end
    }

    #[inline(always)]
    fn bump(&mut self) {
        if self.pos < self.end {
            self.pos += 1;
        }
    }

    #[inline(always)]
    fn eat(&mut self, k: T) -> bool {
        if self.at(k) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, k: T) -> bool {
        if self.eat(k) {
            true
        } else {
            self.error_here();
            false
        }
    }

    // ---- Nodes -------------------------------------------------------------------------------

    #[inline(always)]
    fn mark(&self) -> Mark {
        Mark { node: self.nodes.len() as u32, tok: self.pos as u32 }
    }

    #[inline(always)]
    fn done(&mut self, m: Mark, kind: K) {
        self.nodes.push(PNode { kind, tok_start: m.tok, tok_end: self.pos as u32, sub_start: m.node });
    }

    /// A node for exactly the current token.
    #[inline(always)]
    fn leaf(&mut self, kind: K) {
        let m = self.mark();
        self.bump();
        self.done(m, kind);
    }

    fn rollback(&mut self, m: Mark, errors: u32) {
        self.nodes.truncate(m.node as usize);
        self.pos = m.tok as usize;
        self.errors = errors;
    }

    /// Record a syntax error at the current token without consuming it.
    fn error_here(&mut self) {
        let m = self.mark();
        self.done(m, K::Error);
        self.errors += 1;
    }

    /// Record a syntax error and skip the current token, so that a loop always moves.
    fn error_bump(&mut self) {
        let m = self.mark();
        self.bump();
        self.done(m, K::Error);
        self.errors += 1;
    }

    // ---- Lookahead ---------------------------------------------------------------------------

    /// The index just past a balanced `( … )`, `[ … ]`, `{ … }` or `< … >` group starting at `i`.
    fn skip_group(&self, mut i: usize) -> usize {
        let (open, close) = match self.kind_at(i) {
            T::LPar => (T::LPar, T::RPar),
            T::LBracket => (T::LBracket, T::RBracket),
            T::LBrace => (T::LBrace, T::RBrace),
            T::Lt => (T::Lt, T::Gt),
            _ => return i,
        };
        let mut depth = 0i32;
        loop {
            let k = self.kind_at(i);
            if k == T::Eof {
                return i;
            }
            if k == open {
                depth += 1;
            } else if k == close {
                depth -= 1;
                if depth == 0 {
                    return i + 1;
                }
            }
            i += 1;
        }
    }

    /// The index just past an annotation starting at the `@` at `i`.
    fn skip_annotation(&self, i: usize) -> usize {
        let mut j = i + 1;
        if self.kind_at(j) == T::Ident
            && self.kind_at(j + 1) == T::Colon
            && is_use_site_target(self.soft_at(j))
            && matches!(self.kind_at(j + 2), T::Ident | T::LBracket)
        {
            j += 2;
        }
        if self.kind_at(j) == T::LBracket {
            return self.skip_group(j);
        }
        if self.kind_at(j) != T::Ident {
            return j;
        }
        j += 1;
        while self.kind_at(j) == T::Dot && self.kind_at(j + 1) == T::Ident {
            j += 2;
        }
        if self.kind_at(j) == T::Lt {
            j = self.skip_group(j);
        }
        if self.kind_at(j) == T::LPar {
            j = self.skip_group(j);
        }
        j
    }

    /// The index just past any modifiers and annotations starting at `i`.
    fn skip_modifiers(&self, mut i: usize) -> usize {
        loop {
            match self.kind_at(i) {
                T::At => {
                    let j = self.skip_annotation(i);
                    if j == i + 1 {
                        return i;
                    }
                    i = j;
                }
                T::Ident => {
                    let s = self.soft_at(i);
                    if s.is_modifier() {
                        i += 1;
                    } else if s == Soft::Context && self.kind_at(i + 1) == T::LPar {
                        i = self.skip_group(i + 1);
                    } else {
                        return i;
                    }
                }
                T::Fun if self.kind_at(i + 1) == T::Interface => i += 1,
                _ => return i,
            }
        }
    }

    /// Whether a declaration starts here: modifiers and annotations, then a declaration keyword.
    fn at_declaration(&self, ctx: Ctx) -> bool {
        let i = self.skip_modifiers(self.pos);
        match self.kind_at(i) {
            T::Val | T::Var | T::Class | T::Interface | T::TypeAlias => true,
            // In a block, `fun (` is an anonymous function and `object :` an object literal:
            // expressions, unless something in front (a modifier) says otherwise.
            T::Fun => ctx != Ctx::Local || i != self.pos || self.is_named_fun(i),
            T::Object => ctx != Ctx::Local || i != self.pos || self.kind_at(i + 1) == T::Ident,
            T::Ident if ctx == Ctx::Member => {
                let s = self.soft_at(i);
                (s == Soft::Constructor && self.kind_at(i + 1) == T::LPar)
                    || (s == Soft::Init && self.kind_at(i + 1) == T::LBrace)
            }
            _ => false,
        }
    }

    /// Whether the `fun` at `i` is followed by a name, rather than by its parameters.
    fn is_named_fun(&self, i: usize) -> bool {
        match self.kind_at(i + 1) {
            T::LPar => false,
            T::Lt => true,
            _ => {
                // `fun Foo.(x)`, an anonymous function with a receiver, has no name either.
                let mut j = i + 1;
                loop {
                    match self.kind_at(j) {
                        T::Ident => j += 1,
                        T::Dot | T::SafeAccess | T::Quest => j += 1,
                        T::Lt => j = self.skip_group(j),
                        T::LPar => return self.kind_at(j - 1) == T::Ident,
                        _ => return true,
                    }
                }
            }
        }
    }

    /// Where the receiver type of a function or property ends: the index of the last `.` or `?.`
    /// before the name, or `None` if the declaration has no receiver.
    fn receiver_dot(&self) -> Option<usize> {
        let mut i = self.pos;
        while self.kind_at(i) == T::At {
            let j = self.skip_annotation(i);
            if j == i + 1 {
                break;
            }
            i = j;
        }
        if self.kind_at(i) == T::LPar {
            i = self.skip_group(i);
        }
        let mut depth = 0i32;
        let mut last = None;
        loop {
            let k = self.kind_at(i);
            match k {
                T::Eof => break,
                T::Lt | T::LBracket => depth += 1,
                T::LPar => {
                    // At the top level a `(` opens the parameters, or a function type's
                    // (`A.(B) -> C`), which is still part of the receiver.
                    if depth == 0 {
                        let after = self.skip_group(i);
                        if self.kind_at(after) == T::Arrow {
                            i = after;
                            continue;
                        }
                        break;
                    }
                    depth += 1;
                }
                T::Gt | T::RBracket | T::RPar => {
                    depth -= 1;
                    if depth < 0 {
                        break;
                    }
                }
                T::Dot | T::SafeAccess if depth == 0 => last = Some(i),
                T::Eq | T::Colon | T::LBrace | T::RBrace | T::Semi if depth == 0 => break,
                T::Ident if depth == 0 => {
                    // Two names in a row are not a type: `val x by y.z`, `val x get() = …`.
                    if self.kind_at(i + 1) == T::Ident {
                        break;
                    }
                }
                T::Ident | T::Comma | T::Quest | T::Mul | T::In | T::Arrow | T::At | T::And => {}
                T::Dot | T::SafeAccess | T::Colon => {}
                _ => break,
            }
            i += 1;
        }
        last
    }

    // ---- File --------------------------------------------------------------------------------

    fn file(&mut self) {
        let m = self.mark();
        // File annotations: `@file:JvmName("X")`.
        let fm = self.mark();
        let mut any = false;
        while self.at(T::At) && self.soft_at(self.pos + 1) == Soft::File && self.nth(2) == T::Colon {
            self.annotation(false);
            any = true;
        }
        if any {
            self.done(fm, K::FileAnnotationList);
        }
        if self.at(T::Package) {
            let pm = self.mark();
            self.bump();
            self.qualified_name();
            self.eat(T::Semi);
            self.done(pm, K::PackageDirective);
        }
        let im = self.mark();
        let mut any = false;
        while self.at_soft(Soft::Import) && matches!(self.nth(1), T::Ident) && !self.nl_at(self.pos + 1) {
            let dm = self.mark();
            self.bump();
            self.qualified_name();
            if self.at(T::Dot) && self.nth(1) == T::Mul {
                self.bump();
                self.bump();
            }
            if self.at(T::As) {
                self.bump();
                if self.at(T::Ident) {
                    self.leaf(K::Name);
                } else {
                    self.error_here();
                }
            }
            self.eat(T::Semi);
            self.done(dm, K::ImportDirective);
            any = true;
        }
        if any {
            self.done(im, K::ImportList);
        }
        self.statements(Ctx::TopLevel, T::Eof);
        // Whatever is left (an unmatched `}`) is an error, but must still be consumed.
        while !self.at(T::Eof) {
            self.error_bump();
            self.statements(Ctx::TopLevel, T::Eof);
        }
        self.done(m, K::File);
    }

    fn qualified_name(&mut self) {
        if !self.at(T::Ident) {
            self.error_here();
            return;
        }
        self.bump();
        while self.at(T::Dot) && self.nth(1) == T::Ident {
            self.bump();
            self.bump();
        }
    }

    // ---- Statements --------------------------------------------------------------------------

    /// Statements up to (not including) `until`, separated by newlines or semicolons.
    fn statements(&mut self, ctx: Ctx, until: T) {
        loop {
            while self.eat(T::Semi) {}
            let k = self.kind();
            if k == until || k == T::Eof || (until == T::Eof && k == T::RBrace) {
                break;
            }
            if k == T::RBrace || k == T::LongTemplateEnd || k == T::RPar || k == T::RBracket {
                // A closer that isn't ours: let whoever is waiting for it have it.
                break;
            }
            let before = self.pos;
            self.statement(ctx);
            if self.pos == before {
                self.error_bump();
                continue;
            }
            let k = self.kind();
            if !(k == T::Semi || k == until || k == T::Eof || k == T::RBrace || self.nl()) {
                // Two statements on a line with nothing between them: we misread something.
                self.error_here();
            }
        }
    }

    fn statement(&mut self, ctx: Ctx) {
        if self.at_declaration(ctx) {
            self.declaration(ctx);
            return;
        }
        if self.at(T::At) {
            // Not a declaration, so the annotations are on an expression: the whole statement.
            let m = self.mark();
            let mut any = false;
            while self.at(T::At) {
                let before = self.pos;
                self.annotation(false);
                if self.pos == before {
                    break;
                }
                any = true;
            }
            self.expr();
            if any {
                self.done(m, K::Annotated);
            }
            return;
        }
        self.expr();
    }

    fn block(&mut self) {
        let m = self.mark();
        if !self.expect(T::LBrace) {
            return;
        }
        let saved = self.enter(true);
        self.statements(Ctx::Local, T::RBrace);
        self.leave(saved);
        self.expect(T::RBrace);
        self.done(m, K::Block);
    }

    // ---- Modifiers and annotations -----------------------------------------------------------

    /// Modifiers and annotations, if any. Returns a bit set of the modifier keywords seen.
    fn modifiers(&mut self) -> u64 {
        let m = self.mark();
        let mut seen = 0u64;
        let mut any = false;
        loop {
            match self.kind() {
                T::At => {
                    let before = self.pos;
                    self.annotation(false);
                    if self.pos == before {
                        break;
                    }
                }
                T::Ident => {
                    let s = self.soft();
                    if s.is_modifier() {
                        seen |= 1u64 << (s as u8);
                        self.bump();
                    } else if s == Soft::Context && self.nth(1) == T::LPar {
                        self.context_receivers();
                    } else {
                        break;
                    }
                }
                T::Fun if self.nth(1) == T::Interface => self.bump(),
                _ => break,
            }
            any = true;
        }
        if any {
            self.done(m, K::ModifierList);
        }
        seen
    }

    fn context_receivers(&mut self) {
        let m = self.mark();
        self.bump(); // context
        self.bump(); // (
        while !self.at(T::RPar) && !self.at(T::Eof) {
            let before = self.pos;
            // A context parameter is `name: Type`; a context receiver is just the type.
            if self.at(T::Ident) && self.nth(1) == T::Colon {
                let pm = self.mark();
                self.leaf(K::Name);
                self.bump();
                self.type_ref();
                self.done(pm, K::ValueParameter);
            } else {
                self.type_ref();
            }
            if !self.eat(T::Comma) {
                break;
            }
            if self.pos == before {
                self.error_bump();
            }
        }
        self.expect(T::RPar);
        self.done(m, K::ContextReceiverList);
    }

    /// Modifiers on a parameter. A parameter may be *named* like a modifier (`value: Int`), so a
    /// modifier word counts only when another word, `val`/`var` or an annotation follows it.
    fn parameter_modifiers(&mut self) {
        let m = self.mark();
        let mut any = false;
        loop {
            match self.kind() {
                T::At => {
                    let before = self.pos;
                    self.annotation(false);
                    if self.pos == before {
                        break;
                    }
                }
                T::Ident
                    if self.soft().is_modifier() && matches!(self.nth(1), T::Ident | T::Val | T::Var | T::At) =>
                {
                    self.bump()
                }
                _ => break,
            }
            any = true;
        }
        if any {
            self.done(m, K::ModifierList);
        }
    }

    /// `@Name`, `@Name(args)`, `@target:Name`, `@[A B]`. In a type, arguments must touch the
    /// name: `@Composable () -> Unit` is an annotated function type, not an annotation call.
    fn annotation(&mut self, in_type: bool) {
        let m = self.mark();
        if !self.eat(T::At) {
            return;
        }
        if self.at(T::Ident)
            && self.nth(1) == T::Colon
            && is_use_site_target(self.soft())
            && matches!(self.nth(2), T::Ident | T::LBracket)
        {
            self.bump();
            self.bump();
        }
        if self.at(T::LBracket) {
            self.bump();
            while !self.at(T::RBracket) && !self.at(T::Eof) {
                let before = self.pos;
                let em = self.mark();
                self.annotation_body(in_type);
                self.done(em, K::AnnotationEntry);
                if self.pos == before {
                    self.error_bump();
                }
            }
            self.expect(T::RBracket);
            self.done(m, K::Annotation);
            return;
        }
        if !self.at(T::Ident) {
            // A lone `@`: put the token back for whoever can use it.
            self.nodes.truncate(m.node as usize);
            self.pos = m.tok as usize;
            return;
        }
        self.annotation_body(in_type);
        self.done(m, K::AnnotationEntry);
    }

    fn annotation_body(&mut self, in_type: bool) {
        let tm = self.mark();
        let um = self.mark();
        if self.at(T::Ident) {
            self.leaf(K::NameRef);
        } else {
            self.error_here();
        }
        self.done(um, K::UserType);
        while self.at(T::Dot) && self.nth(1) == T::Ident {
            self.bump();
            self.leaf(K::NameRef);
            self.done(um, K::UserType);
        }
        self.done(tm, K::TypeReference);
        if self.at(T::Lt) {
            self.try_type_args();
        }
        if self.at(T::LPar) && !(in_type && !self.adjacent(self.pos)) {
            self.value_args();
        }
    }

    // ---- Declarations ------------------------------------------------------------------------

    fn declaration(&mut self, ctx: Ctx) {
        let m = self.mark();
        let mods = self.modifiers();
        match self.kind() {
            T::Class | T::Interface => self.class(m, mods),
            T::Object => self.object(m),
            T::Fun => self.function(m),
            T::Val | T::Var => self.property(m, ctx),
            T::TypeAlias => self.type_alias(m),
            T::Ident if self.soft() == Soft::Constructor => self.secondary_constructor(m),
            T::Ident if self.soft() == Soft::Init && self.nth(1) == T::LBrace => {
                self.bump();
                self.block();
                self.done(m, K::ClassInitializer);
            }
            _ => {
                self.error_here();
            }
        }
    }

    fn name(&mut self) {
        if self.at(T::Ident) {
            self.leaf(K::Name);
        } else {
            self.error_here();
        }
    }

    fn class(&mut self, m: Mark, mods: u64) {
        self.bump(); // class | interface
        self.name();
        if self.at(T::Lt) {
            self.type_params();
        }
        // Primary constructor: `(…)`, or modifiers and `constructor(…)`.
        if self.at(T::LPar) {
            let cm = self.mark();
            self.value_params();
            self.done(cm, K::PrimaryConstructor);
        } else {
            let j = self.skip_modifiers(self.pos);
            if self.soft_at(j) == Soft::Constructor && self.kind_at(j) == T::Ident {
                let cm = self.mark();
                self.modifiers();
                self.bump();
                if self.at(T::LPar) {
                    self.value_params();
                } else {
                    self.error_here();
                }
                self.done(cm, K::PrimaryConstructor);
            }
        }
        if self.at(T::Colon) {
            self.bump();
            self.super_types();
        }
        if self.at_soft(Soft::Where) {
            self.type_constraints();
        }
        if self.at(T::LBrace) {
            self.class_body(mods & (1u64 << (Soft::Enum as u8)) != 0);
        }
        self.done(m, K::Class);
    }

    fn object(&mut self, m: Mark) {
        self.bump(); // object
        if self.at(T::Ident) {
            self.leaf(K::Name);
        }
        if self.at(T::Colon) {
            self.bump();
            self.super_types();
        }
        if self.at(T::LBrace) {
            self.class_body(false);
        }
        self.done(m, K::ObjectDeclaration);
    }

    fn super_types(&mut self) {
        let m = self.mark();
        loop {
            let em = self.mark();
            let before = self.pos;
            let tm = self.mark();
            // Annotations on a supertype.
            let am = self.mark();
            let mut any = false;
            while self.at(T::At) {
                let b = self.pos;
                self.annotation(true);
                if self.pos == b {
                    break;
                }
                any = true;
            }
            if any {
                self.done(am, K::ModifierList);
            }
            self.type_element();
            self.done(tm, K::TypeReference);
            if self.at(T::LPar) {
                self.value_args();
                self.done(em, K::SuperTypeCallEntry);
            } else if self.at_soft(Soft::By) {
                self.bump();
                let saved = std::mem::replace(&mut self.no_trailing_lambda, true);
                self.expr();
                self.no_trailing_lambda = saved;
                self.done(em, K::DelegatedSuperTypeEntry);
            } else {
                self.done(em, K::SuperTypeEntry);
            }
            if self.pos == before {
                break;
            }
            if !self.eat(T::Comma) {
                break;
            }
        }
        self.done(m, K::SuperTypeList);
    }

    fn class_body(&mut self, is_enum: bool) {
        let m = self.mark();
        self.bump(); // {
        let saved = self.enter(true);
        if is_enum {
            self.enum_entries();
        }
        loop {
            while self.eat(T::Semi) {}
            if self.at(T::RBrace) || self.at(T::Eof) {
                break;
            }
            let before = self.pos;
            if self.at_declaration(Ctx::Member) {
                self.declaration(Ctx::Member);
            } else {
                self.error_bump();
            }
            if self.pos == before {
                self.error_bump();
            }
        }
        self.leave(saved);
        self.expect(T::RBrace);
        self.done(m, K::ClassBody);
    }

    fn enum_entries(&mut self) {
        loop {
            if self.at(T::Semi) {
                self.bump();
                return;
            }
            if self.at(T::RBrace) || self.at(T::Eof) {
                return;
            }
            // Members may follow the entries without a `;` only in broken code; stop politely.
            if self.at_declaration(Ctx::Member) {
                return;
            }
            let j = self.skip_modifiers(self.pos);
            if self.kind_at(j) != T::Ident && !(j > self.pos && self.kind_at(j - 1) == T::Ident) {
                return;
            }
            let m = self.mark();
            // An entry may be named like a modifier (`enum class Access { public, private }`): the
            // name is the last word before `,`, `;`, `(`, `{` or `}`.
            let mm = self.mark();
            let mut any = false;
            loop {
                if self.at(T::At) {
                    let b = self.pos;
                    self.annotation(false);
                    if self.pos == b {
                        break;
                    }
                    any = true;
                } else if self.at(T::Ident) && self.soft().is_modifier() && self.nth(1) == T::Ident {
                    self.bump();
                    any = true;
                } else {
                    break;
                }
            }
            if any {
                self.done(mm, K::ModifierList);
            }
            self.name();
            if self.at(T::LPar) {
                self.value_args();
            }
            if self.at(T::LBrace) {
                self.class_body(false);
            }
            self.done(m, K::EnumEntry);
            if !self.eat(T::Comma) {
                if self.at(T::Semi) {
                    self.bump();
                }
                return;
            }
        }
    }

    fn type_params(&mut self) {
        let m = self.mark();
        self.bump(); // <
        while !self.at(T::Gt) && !self.at(T::Eof) {
            let before = self.pos;
            let pm = self.mark();
            // Modifiers: annotations, `reified`, `in`, `out`.
            let mm = self.mark();
            let mut any = false;
            loop {
                if self.at(T::At) {
                    let b = self.pos;
                    self.annotation(false);
                    if self.pos == b {
                        break;
                    }
                } else if self.at(T::In) || (self.at(T::Ident) && self.soft().is_modifier() && self.nth(1) == T::Ident) {
                    self.bump();
                } else {
                    break;
                }
                any = true;
            }
            if any {
                self.done(mm, K::ModifierList);
            }
            self.name();
            if self.eat(T::Colon) {
                self.type_ref();
            }
            self.done(pm, K::TypeParameter);
            if !self.eat(T::Comma) {
                break;
            }
            if self.pos == before {
                self.error_bump();
            }
        }
        self.expect(T::Gt);
        self.done(m, K::TypeParameterList);
    }

    fn type_constraints(&mut self) {
        let m = self.mark();
        self.bump(); // where
        loop {
            let cm = self.mark();
            while self.at(T::At) {
                let b = self.pos;
                self.annotation(false);
                if self.pos == b {
                    break;
                }
            }
            if self.at(T::Ident) {
                self.leaf(K::NameRef);
            } else {
                self.error_here();
            }
            self.expect(T::Colon);
            self.type_ref();
            self.done(cm, K::TypeConstraint);
            if !self.eat(T::Comma) {
                break;
            }
        }
        self.done(m, K::TypeConstraintList);
    }

    /// `( param, … )` of a function or constructor.
    fn value_params(&mut self) {
        let m = self.mark();
        self.bump(); // (
        let saved = self.enter(false);
        while !self.at(T::RPar) && !self.at(T::Eof) {
            let before = self.pos;
            let pm = self.mark();
            self.parameter_modifiers();
            if self.at(T::Val) || self.at(T::Var) {
                self.bump();
            }
            self.name();
            if self.eat(T::Colon) {
                self.type_ref();
            }
            if self.eat(T::Eq) {
                self.expr();
            }
            self.done(pm, K::ValueParameter);
            if !self.eat(T::Comma) {
                break;
            }
            if self.pos == before {
                self.error_bump();
            }
        }
        self.leave(saved);
        self.expect(T::RPar);
        self.done(m, K::ValueParameterList);
    }

    /// The receiver type of a function or property, when lookahead found the dot that ends it.
    fn receiver(&mut self) {
        if let Some(dot) = self.receiver_dot() {
            let saved_end = self.end;
            self.end = dot;
            let tm = self.mark();
            self.type_ref_contents();
            // `fun T?.foo()`: the `?.` before the name is the receiver's `?` and the dot.
            self.end = saved_end;
            while self.pos < dot {
                // Tokens the type didn't take; shouldn't happen in valid code.
                self.error_bump();
            }
            self.done(tm, K::TypeReference);
            self.bump(); // . or ?.
        }
    }

    fn function(&mut self, m: Mark) {
        self.bump(); // fun
        if self.at(T::Lt) {
            self.type_params();
        }
        self.receiver();
        if self.at(T::Ident) {
            self.leaf(K::Name);
        }
        if self.at(T::Lt) {
            self.type_params();
        }
        if self.at(T::LPar) {
            self.value_params();
        } else {
            self.error_here();
        }
        if self.eat(T::Colon) {
            self.type_ref();
        }
        if self.at_soft(Soft::Where) {
            self.type_constraints();
        }
        if self.at(T::LBrace) {
            self.block();
        } else if self.eat(T::Eq) {
            self.expr();
        }
        self.done(m, K::Fun);
    }

    fn property(&mut self, m: Mark, ctx: Ctx) {
        self.bump(); // val | var
        if self.at(T::Lt) {
            self.type_params();
        }
        let mut kind = K::Property;
        if self.at(T::LPar) && self.receiver_dot().is_none() {
            self.destructuring_entries();
            kind = K::DestructuringDeclaration;
        } else {
            self.receiver();
            self.name();
        }
        if self.eat(T::Colon) {
            self.type_ref();
        }
        if self.at_soft(Soft::Where) {
            self.type_constraints();
        }
        if self.eat(T::Eq) {
            self.expr();
        } else if self.at_soft(Soft::By) {
            let dm = self.mark();
            self.bump();
            self.expr();
            self.done(dm, K::PropertyDelegate);
        }
        if ctx != Ctx::Local && kind == K::Property {
            // Accessors: `get() = …`, `private set`, each with its own modifiers.
            loop {
                let mut j = self.pos;
                if self.kind_at(j) == T::Semi {
                    j += 1;
                }
                let k = self.skip_modifiers(j);
                let s = self.soft_at(k);
                if self.kind_at(k) != T::Ident || !(s == Soft::Get || s == Soft::Set) {
                    break;
                }
                let after = self.kind_at(k + 1);
                let bodiless = matches!(after, T::Semi | T::RBrace | T::Eof) || self.nl_at(k + 1);
                if !(after == T::LPar || bodiless) {
                    break;
                }
                // A bare `get`/`set` on a line of its own is an accessor only with modifiers
                // (`private set`); otherwise it is the next statement of a script.
                if after != T::LPar && k == j && ctx == Ctx::TopLevel {
                    break;
                }
                self.eat(T::Semi);
                let am = self.mark();
                self.modifiers();
                self.bump(); // get | set
                if self.at(T::LPar) {
                    let pm = self.mark();
                    self.bump();
                    if !self.at(T::RPar) {
                        let vm = self.mark();
                        self.parameter_modifiers();
                        self.name();
                        if self.eat(T::Colon) {
                            self.type_ref();
                        }
                        self.done(vm, K::ValueParameter);
                        self.eat(T::Comma);
                    }
                    self.expect(T::RPar);
                    self.done(pm, K::ValueParameterList);
                    if self.eat(T::Colon) {
                        self.type_ref();
                    }
                    if self.at(T::LBrace) {
                        self.block();
                    } else if self.eat(T::Eq) {
                        self.expr();
                    }
                }
                self.done(am, K::PropertyAccessor);
            }
        }
        self.done(m, kind);
    }

    /// `(a, b: Int, _)` in a destructuring declaration, a `for` or a lambda parameter.
    fn destructuring_entries(&mut self) {
        self.bump(); // (
        while !self.at(T::RPar) && !self.at(T::Eof) {
            let before = self.pos;
            let em = self.mark();
            self.parameter_modifiers();
            if self.at(T::Val) || self.at(T::Var) {
                self.bump();
            }
            self.name();
            if self.eat(T::Colon) {
                self.type_ref();
            }
            if self.eat(T::Eq) {
                // Name-based destructuring: `(val a = x)`.
                self.expr();
            }
            self.done(em, K::DestructuringEntry);
            if !self.eat(T::Comma) {
                break;
            }
            if self.pos == before {
                self.error_bump();
            }
        }
        self.expect(T::RPar);
    }

    fn type_alias(&mut self, m: Mark) {
        self.bump();
        self.name();
        if self.at(T::Lt) {
            self.type_params();
        }
        self.expect(T::Eq);
        self.type_ref();
        self.done(m, K::TypeAlias);
    }

    fn secondary_constructor(&mut self, m: Mark) {
        self.bump(); // constructor
        if self.at(T::LPar) {
            self.value_params();
        } else {
            self.error_here();
        }
        if self.eat(T::Colon) {
            let dm = self.mark();
            if self.at(T::This) || self.at(T::Super) {
                self.bump();
            } else {
                self.error_here();
            }
            if self.at(T::LPar) {
                self.value_args();
            }
            self.done(dm, K::ConstructorDelegationCall);
        }
        if self.at(T::LBrace) {
            self.block();
        }
        self.done(m, K::SecondaryConstructor);
    }

    // ---- Types -------------------------------------------------------------------------------

    fn type_ref(&mut self) {
        let m = self.mark();
        self.type_ref_contents();
        self.done(m, K::TypeReference);
    }

    fn type_ref_contents(&mut self) {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            self.depth -= 1;
            self.error_here();
            return;
        }
        // Annotations and `suspend`.
        let mm = self.mark();
        let mut any = false;
        loop {
            if self.at(T::At) {
                let b = self.pos;
                self.annotation(true);
                if self.pos == b {
                    break;
                }
                any = true;
            } else if self.at_soft(Soft::Suspend) && !matches!(self.nth(1), T::Dot | T::Lt | T::Comma | T::Gt | T::RPar | T::Quest | T::Eq | T::Eof) {
                self.bump();
                any = true;
            } else {
                break;
            }
        }
        if any {
            self.done(mm, K::ModifierList);
        }
        if self.at_soft(Soft::Context) && self.nth(1) == T::LPar {
            self.context_receivers();
        }
        self.type_element();
        self.depth -= 1;
    }

    /// A type without leading modifiers: a name, a function type, a parenthesised type; then any
    /// `?`, a function type it is the receiver of, or `& Any`.
    fn type_element(&mut self) {
        let tm = self.mark();
        match self.kind() {
            T::LPar => {
                let after = self.skip_group(self.pos);
                if self.kind_at(after) == T::Arrow {
                    self.function_type_params();
                    self.bump(); // ->
                    self.type_ref();
                    self.done(tm, K::FunctionType);
                } else {
                    self.bump();
                    self.type_ref_contents();
                    self.expect(T::RPar);
                }
            }
            T::Ident => {
                if self.soft() == Soft::Dynamic && !matches!(self.nth(1), T::Dot | T::Lt) {
                    self.bump();
                    self.done(tm, K::DynamicType);
                } else {
                    self.user_type();
                }
            }
            _ => {
                self.error_here();
                return;
            }
        }
        loop {
            match self.kind() {
                T::Quest => {
                    self.bump();
                    self.done(tm, K::NullableType);
                }
                T::Dot if self.nth(1) == T::LPar => {
                    self.done(tm, K::FunctionTypeReceiver);
                    self.bump();
                    self.function_type_params();
                    self.expect(T::Arrow);
                    self.type_ref();
                    self.done(tm, K::FunctionType);
                }
                T::SafeAccess if self.nth(1) == T::LPar => {
                    // `A?.(B) -> C`: the lexer read `?.` as one token.
                    self.bump();
                    self.done(tm, K::FunctionTypeReceiver);
                    self.function_type_params();
                    self.expect(T::Arrow);
                    self.type_ref();
                    self.done(tm, K::FunctionType);
                }
                T::And => {
                    self.bump();
                    self.type_ref_contents();
                    self.done(tm, K::IntersectionType);
                }
                _ => break,
            }
        }
    }

    fn function_type_params(&mut self) {
        let m = self.mark();
        self.bump(); // (
        while !self.at(T::RPar) && !self.at(T::Eof) {
            let before = self.pos;
            let pm = self.mark();
            if self.at(T::Ident) && self.nth(1) == T::Colon {
                self.leaf(K::Name);
                self.bump();
            }
            self.type_ref();
            self.done(pm, K::ValueParameter);
            if !self.eat(T::Comma) {
                break;
            }
            if self.pos == before {
                self.error_bump();
            }
        }
        self.expect(T::RPar);
        self.done(m, K::ValueParameterList);
    }

    fn user_type(&mut self) {
        let m = self.mark();
        self.leaf(K::NameRef);
        if self.at(T::Lt) {
            self.type_args();
        }
        self.done(m, K::UserType);
        while self.at(T::Dot) && self.nth(1) == T::Ident {
            self.bump();
            self.leaf(K::NameRef);
            if self.at(T::Lt) {
                self.type_args();
            }
            self.done(m, K::UserType);
        }
    }

    fn type_args(&mut self) {
        let m = self.mark();
        self.bump(); // <
        while !self.at(T::Gt) && !self.at(T::Eof) {
            let before = self.pos;
            let pm = self.mark();
            if self.at(T::Mul) {
                self.bump();
            } else {
                // Variance: `in T`, `out T`.
                let mm = self.mark();
                if self.at(T::In) || (self.at_soft(Soft::Out) && !matches!(self.nth(1), T::Comma | T::Gt | T::Dot | T::Lt | T::Quest)) {
                    self.bump();
                    self.done(mm, K::ModifierList);
                }
                self.type_ref();
            }
            self.done(pm, K::TypeProjection);
            if !self.eat(T::Comma) {
                break;
            }
            if self.pos == before {
                self.error_bump();
            }
        }
        self.expect(T::Gt);
        self.done(m, K::TypeArgumentList);
    }

    /// `<…>` after an expression is type arguments only if it parses as them; otherwise it was a
    /// comparison, and we put everything back.
    fn try_type_args(&mut self) -> bool {
        let m = self.mark();
        let errors = self.errors;
        self.type_args();
        if self.errors != errors {
            self.rollback(m, errors);
            return false;
        }
        true
    }

    // ---- Expressions -------------------------------------------------------------------------

    fn expr(&mut self) {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            self.depth -= 1;
            self.error_bump();
            return;
        }
        self.binary(1);
        self.depth -= 1;
    }

    /// Binary operators by precedence climbing. Levels, loosest first:
    /// 1 assignment, 2 `||`, 3 `&&`, 4 equality, 5 comparison, 6 `in`/`is`, 7 `?:`, 8 infix
    /// function, 9 range, 10 additive, 11 multiplicative, 12 `as`.
    fn binary(&mut self, min: u8) {
        let m = self.mark();
        self.prefix();
        loop {
            let k = self.kind();
            let level = match k {
                T::Eq | T::PlusEq | T::MinusEq | T::MulEq | T::DivEq | T::PercEq => 1,
                T::OrOr => 2,
                T::AndAnd => 3,
                T::EqEq | T::ExclEq | T::EqEqEq | T::ExclEqEq => 4,
                T::Lt | T::Gt | T::LtEq | T::GtEq => 5,
                T::In | T::NotIn | T::Is | T::NotIs => 6,
                T::Elvis => 7,
                T::Ident => 8,
                T::Range | T::RangeUntil => 9,
                T::Plus | T::Minus => 10,
                T::Mul | T::Div | T::Perc => 11,
                T::As | T::AsSafe => 12,
                _ => 0,
            };
            if level == 0 || level < min {
                break;
            }
            // A newline ends the expression, except before the operators that may lead a line.
            if self.nl() && !matches!(k, T::As | T::AsSafe | T::Elvis | T::AndAnd | T::OrOr) {
                break;
            }
            self.leaf(K::OperationRef);
            match level {
                12 => {
                    self.type_ref();
                    self.done(m, K::BinaryWithType);
                }
                6 if k == T::Is || k == T::NotIs => {
                    self.type_ref();
                    self.done(m, K::IsExpr);
                }
                _ => {
                    self.binary(level + 1);
                    self.done(m, K::Binary);
                }
            }
        }
    }

    fn prefix(&mut self) {
        match self.kind() {
            T::Minus | T::Plus | T::MinusMinus | T::PlusPlus | T::Excl | T::ExclExcl => {
                let m = self.mark();
                self.leaf(K::OperationRef);
                self.prefix();
                self.done(m, K::Prefix);
            }
            T::At => {
                let m = self.mark();
                let before = self.pos;
                self.annotation(false);
                if self.pos == before {
                    self.error_bump();
                    return;
                }
                self.prefix();
                self.done(m, K::Annotated);
            }
            T::Ident if self.nth(1) == T::At && self.adjacent(self.pos + 1) => {
                // A label: `loop@ for (…)`, `run@{ … }`.
                let m = self.mark();
                let lm = self.mark();
                self.bump();
                self.bump();
                self.done(lm, K::LabelQualifier);
                self.prefix();
                self.done(m, K::Labeled);
            }
            _ => self.postfix(),
        }
    }

    fn postfix(&mut self) {
        let m = self.mark();
        if self.at(T::ColonColon) {
            // `::name`, a reference with no receiver.
            self.bump();
            if self.at(T::Class) {
                self.bump();
                self.done(m, K::ClassLiteral);
            } else {
                if self.at(T::Ident) {
                    self.leaf(K::NameRef);
                } else {
                    self.error_here();
                }
                self.done(m, K::CallableRef);
            }
        } else {
            self.atom();
        }
        loop {
            let k = self.kind();
            match k {
                T::Dot | T::SafeAccess => {
                    self.bump();
                    self.selector();
                    self.done(m, if k == T::Dot { K::DotQualified } else { K::SafeQualified });
                }
                _ if self.nl() => break,
                T::LBracket => {
                    let im = self.mark();
                    self.bump();
                    let saved = self.enter(false);
                    while !self.at(T::RBracket) && !self.at(T::Eof) {
                        let before = self.pos;
                        self.expr();
                        if !self.eat(T::Comma) {
                            break;
                        }
                        if self.pos == before {
                            self.error_bump();
                        }
                    }
                    self.leave(saved);
                    self.expect(T::RBracket);
                    self.done(im, K::Indices);
                    self.done(m, K::ArrayAccess);
                }
                T::PlusPlus | T::MinusMinus | T::ExclExcl => {
                    self.leaf(K::OperationRef);
                    self.done(m, K::Postfix);
                }
                T::ColonColon => {
                    self.bump();
                    if self.at(T::Class) {
                        self.bump();
                        self.done(m, K::ClassLiteral);
                    } else {
                        if self.at(T::Ident) {
                            self.leaf(K::NameRef);
                        } else {
                            self.error_here();
                        }
                        self.done(m, K::CallableRef);
                    }
                }
                T::Quest if self.nth(1) == T::ColonColon => {
                    // `Type?::member`.
                    self.bump();
                }
                _ => {
                    if self.call_suffix() {
                        self.done(m, K::Call);
                    } else {
                        break;
                    }
                }
            }
        }
    }

    /// What follows a `.`: a name (or other atom), with a call suffix if one follows on the line.
    fn selector(&mut self) {
        let m = self.mark();
        self.atom();
        if !self.nl() && self.call_suffix() {
            self.done(m, K::Call);
        }
    }

    /// Whether a lambda argument starts here: `{`, `label@{`, or `@Annotation {`.
    fn at_lambda_argument(&self) -> bool {
        if self.no_trailing_lambda {
            return false;
        }
        match self.kind() {
            T::LBrace => true,
            T::Ident => self.nth(1) == T::At && self.adjacent(self.pos + 1) && self.nth(2) == T::LBrace && !self.nl(),
            T::At => {
                if self.nl() {
                    return false;
                }
                let mut i = self.pos;
                while self.kind_at(i) == T::At {
                    let j = self.skip_annotation(i);
                    if j == i + 1 {
                        return false;
                    }
                    i = j;
                }
                self.kind_at(i) == T::LBrace
            }
            _ => false,
        }
    }

    fn lambda_arguments(&mut self) -> bool {
        let mut any = false;
        while self.at_lambda_argument() {
            let m = self.mark();
            match self.kind() {
                T::LBrace => self.lambda(),
                T::Ident => {
                    let lm = self.mark();
                    let qm = self.mark();
                    self.bump();
                    self.bump();
                    self.done(qm, K::LabelQualifier);
                    self.lambda();
                    self.done(lm, K::Labeled);
                }
                _ => {
                    let am = self.mark();
                    while self.at(T::At) {
                        self.annotation(false);
                    }
                    self.lambda();
                    self.done(am, K::Annotated);
                }
            }
            self.done(m, K::LambdaArgument);
            any = true;
        }
        any
    }

    /// Type arguments, value arguments and lambda arguments after a callee. False if none.
    fn call_suffix(&mut self) -> bool {
        match self.kind() {
            T::LPar => {
                self.value_args();
                self.lambda_arguments();
                true
            }
            T::Lt => {
                if !self.try_type_args() {
                    return false;
                }
                if !self.nl() && self.at(T::LPar) {
                    self.value_args();
                }
                self.lambda_arguments();
                true
            }
            _ => self.lambda_arguments(),
        }
    }

    fn value_args(&mut self) {
        let m = self.mark();
        self.bump(); // (
        let saved = self.enter(false);
        while !self.at(T::RPar) && !self.at(T::Eof) {
            let before = self.pos;
            let am = self.mark();
            if self.at(T::Ident) && self.nth(1) == T::Eq {
                self.leaf(K::ValueArgumentName);
                self.bump();
            }
            self.eat(T::Mul);
            self.expr();
            self.done(am, K::ValueArgument);
            if !self.eat(T::Comma) {
                break;
            }
            if self.pos == before {
                self.error_bump();
            }
        }
        self.leave(saved);
        self.expect(T::RPar);
        self.done(m, K::ValueArgumentList);
    }

    fn label_ref(&mut self) {
        // `return@label`: the `@` touches the keyword and the name touches the `@`.
        if self.at(T::At) && self.adjacent(self.pos) && self.nth(1) == T::Ident && self.adjacent(self.pos + 1) {
            let m = self.mark();
            self.bump();
            self.bump();
            self.done(m, K::LabelQualifier);
        }
    }

    fn atom(&mut self) {
        let m = self.mark();
        match self.kind() {
            T::LPar => {
                self.bump();
                let saved = self.enter(false);
                self.expr();
                self.leave(saved);
                self.expect(T::RPar);
                self.done(m, K::Parenthesized);
            }
            T::IntLit => self.leaf(K::IntConst),
            T::FloatLit => self.leaf(K::FloatConst),
            T::CharLit => self.leaf(K::CharConst),
            T::True | T::False => self.leaf(K::BoolConst),
            T::Null => self.leaf(K::Null),
            T::OpenQuote => self.string(),
            T::Ident => self.leaf(K::NameRef),
            T::This => {
                self.bump();
                self.label_ref();
                self.done(m, K::This);
            }
            T::Super => {
                self.bump();
                if self.at(T::Lt) {
                    self.try_type_args();
                }
                self.label_ref();
                self.done(m, K::Super);
            }
            T::If => self.if_expr(),
            T::When => self.when_expr(),
            T::Try => self.try_expr(),
            T::For => self.for_loop(),
            T::While => self.while_loop(),
            T::Do => self.do_while(),
            T::Object => {
                let om = self.mark();
                self.bump();
                if self.eat(T::Colon) {
                    self.super_types();
                }
                if self.at(T::LBrace) {
                    self.class_body(false);
                }
                self.done(om, K::ObjectDeclaration);
                self.done(m, K::ObjectLiteral);
            }
            T::Fun => self.function(m),
            T::LBrace => self.lambda(),
            T::LBracket => {
                self.bump();
                while !self.at(T::RBracket) && !self.at(T::Eof) {
                    let before = self.pos;
                    self.expr();
                    if !self.eat(T::Comma) {
                        break;
                    }
                    if self.pos == before {
                        self.error_bump();
                    }
                }
                self.expect(T::RBracket);
                self.done(m, K::CollectionLiteral);
            }
            T::Return => {
                self.bump();
                self.label_ref();
                if !self.nl() && self.at_expr_start() {
                    self.expr();
                }
                self.done(m, K::Return);
            }
            T::Throw => {
                self.bump();
                self.expr();
                self.done(m, K::Throw);
            }
            T::Break => {
                self.bump();
                self.label_ref();
                self.done(m, K::Break);
            }
            T::Continue => {
                self.bump();
                self.label_ref();
                self.done(m, K::Continue);
            }
            T::Val | T::Var | T::Class | T::Interface | T::TypeAlias => {
                // A declaration where an expression was expected (`if (x) val y = …` is not
                // Kotlin, but a `when` branch's single statement can be one).
                self.declaration(Ctx::Local);
            }
            _ => {
                self.error_here();
            }
        }
    }

    fn at_expr_start(&self) -> bool {
        matches!(
            self.kind(),
            T::Ident
                | T::IntLit
                | T::FloatLit
                | T::CharLit
                | T::OpenQuote
                | T::LPar
                | T::LBrace
                | T::LBracket
                | T::This
                | T::Super
                | T::If
                | T::When
                | T::Try
                | T::Object
                | T::Fun
                | T::Throw
                | T::Return
                | T::Break
                | T::Continue
                | T::For
                | T::While
                | T::Do
                | T::Minus
                | T::Plus
                | T::MinusMinus
                | T::PlusPlus
                | T::Excl
                | T::ExclExcl
                | T::At
                | T::ColonColon
                | T::True
                | T::False
                | T::Null
        )
    }

    fn string(&mut self) {
        let m = self.mark();
        self.bump(); // opening quote
        loop {
            match self.kind() {
                T::StrPart => self.leaf(K::LiteralStringEntry),
                T::StrEscape => self.leaf(K::EscapeStringEntry),
                T::ShortTemplate => self.leaf(K::ShortTemplateEntry),
                T::LongTemplateStart => {
                    let em = self.mark();
                    self.bump();
                    let saved = self.enter(true);
                    if !self.at(T::LongTemplateEnd) {
                        self.expr();
                    }
                    self.leave(saved);
                    // Anything left before the `}` is an error, but stay inside the string.
                    while !self.at(T::LongTemplateEnd) && !self.at(T::Eof) && !self.at(T::CloseQuote) {
                        self.error_bump();
                    }
                    self.eat(T::LongTemplateEnd);
                    self.done(em, K::LongTemplateEntry);
                }
                T::CloseQuote => {
                    self.bump();
                    break;
                }
                _ => {
                    self.error_here();
                    break;
                }
            }
        }
        self.done(m, K::StringTemplate);
    }

    /// `{ a, b -> … }`. Whether it has parameters is known only once the `->` turns up, so try
    /// them and take it back if there is none.
    fn lambda(&mut self) {
        let m = self.mark();
        self.bump(); // {
        let saved = self.enter(true);
        if self.at(T::Arrow) {
            let pm = self.mark();
            self.done(pm, K::ValueParameterList);
            self.bump();
        } else if matches!(self.kind(), T::Ident | T::LPar | T::At) {
            let pm = self.mark();
            let errors = self.errors;
            if self.lambda_params() && self.at(T::Arrow) && self.errors == errors {
                self.done(pm, K::ValueParameterList);
                self.bump();
            } else {
                self.rollback(pm, errors);
            }
        }
        let bm = self.mark();
        self.statements(Ctx::Local, T::RBrace);
        self.done(bm, K::Block);
        self.leave(saved);
        self.expect(T::RBrace);
        self.done(m, K::FunctionLiteral);
        self.done(m, K::Lambda);
    }

    fn lambda_params(&mut self) -> bool {
        loop {
            let pm = self.mark();
            if self.at(T::LPar) {
                let dm = self.mark();
                self.destructuring_entries();
                self.done(dm, K::DestructuringDeclaration);
            } else {
                self.parameter_modifiers();
                if !self.at(T::Ident) {
                    return false;
                }
                self.leaf(K::Name);
            }
            if self.at(T::Colon) {
                self.bump();
                self.type_ref();
            }
            self.done(pm, K::ValueParameter);
            match self.kind() {
                T::Comma => {
                    self.bump();
                    if self.at(T::Arrow) {
                        return true;
                    }
                }
                T::Arrow => return true,
                _ => return false,
            }
        }
    }

    /// The body of an `if`, a loop or a `when` branch: a block, or one statement.
    fn control_body(&mut self) {
        if self.at(T::LBrace) {
            // `{ x -> … }` here is a lambda; anything else in braces is a block.
            let lambda = self.nth(1) == T::Arrow || (self.nth(1) == T::Ident && matches!(self.nth(2), T::Arrow | T::Comma));
            if lambda {
                self.expr();
            } else {
                self.block();
            }
        } else if !self.at(T::Semi) {
            self.statement(Ctx::Local);
        }
    }

    fn if_expr(&mut self) {
        let m = self.mark();
        self.bump(); // if
        let cm = self.mark();
        if self.expect(T::LPar) {
            let saved = self.enter(false);
            self.expr();
            self.leave(saved);
            self.expect(T::RPar);
        }
        self.done(cm, K::Condition);
        let tm = self.mark();
        if !self.at(T::Else) {
            self.control_body();
        }
        self.done(tm, K::Then);
        if self.at(T::Semi) && self.nth(1) == T::Else {
            self.bump();
        }
        if self.at(T::Else) {
            self.bump();
            let em = self.mark();
            self.control_body();
            self.done(em, K::Else);
        }
        self.done(m, K::If);
    }

    fn when_expr(&mut self) {
        let m = self.mark();
        self.bump(); // when
        if self.at(T::LPar) {
            self.bump();
            let saved = self.enter(false);
            if self.at_declaration(Ctx::Member) {
                // `when (val x = f())`.
                let pm = self.mark();
                self.modifiers();
                self.property(pm, Ctx::Local);
            } else {
                self.expr();
            }
            self.leave(saved);
            self.expect(T::RPar);
        }
        if self.expect(T::LBrace) {
            let saved = self.enter(true);
            loop {
                while self.eat(T::Semi) {}
                if self.at(T::RBrace) || self.at(T::Eof) {
                    break;
                }
                let before = self.pos;
                self.when_entry();
                if self.pos == before {
                    self.error_bump();
                }
            }
            self.leave(saved);
            self.expect(T::RBrace);
        }
        self.done(m, K::When);
    }

    fn when_entry(&mut self) {
        let m = self.mark();
        if self.at(T::Else) {
            self.bump();
        } else {
            loop {
                let cm = self.mark();
                match self.kind() {
                    T::In | T::NotIn => {
                        self.bump();
                        self.expr();
                        self.done(cm, K::WhenConditionInRange);
                    }
                    T::Is | T::NotIs => {
                        self.bump();
                        self.type_ref();
                        self.done(cm, K::WhenConditionIsPattern);
                    }
                    _ => {
                        self.expr();
                        self.done(cm, K::WhenConditionExpr);
                    }
                }
                if !self.eat(T::Comma) {
                    break;
                }
                if self.at(T::Arrow) {
                    break;
                }
            }
        }
        if self.at(T::If) {
            // A guard: `is Foo if x > 0 ->`.
            let gm = self.mark();
            self.bump();
            self.expr();
            self.done(gm, K::WhenGuard);
        }
        self.expect(T::Arrow);
        self.control_body();
        self.eat(T::Semi);
        self.done(m, K::WhenEntry);
    }

    fn try_expr(&mut self) {
        let m = self.mark();
        self.bump(); // try
        self.block();
        loop {
            if self.at_soft(Soft::Catch) && self.nth(1) == T::LPar {
                let cm = self.mark();
                self.bump();
                let pm = self.mark();
                self.bump(); // (
                let vm = self.mark();
                self.parameter_modifiers();
                self.name();
                if self.eat(T::Colon) {
                    self.type_ref();
                }
                self.done(vm, K::ValueParameter);
                self.eat(T::Comma);
                self.expect(T::RPar);
                self.done(pm, K::ValueParameterList);
                self.block();
                self.done(cm, K::Catch);
            } else if self.at_soft(Soft::Finally) && self.nth(1) == T::LBrace {
                let fm = self.mark();
                self.bump();
                self.block();
                self.done(fm, K::Finally);
            } else {
                break;
            }
        }
        self.done(m, K::Try);
    }

    fn for_loop(&mut self) {
        let m = self.mark();
        self.bump(); // for
        if self.expect(T::LPar) {
            let saved = self.enter(false);
            let pm = self.mark();
            self.parameter_modifiers();
            if self.at(T::Val) || self.at(T::Var) {
                self.bump();
            }
            if self.at(T::LPar) {
                let dm = self.mark();
                self.destructuring_entries();
                self.done(dm, K::DestructuringDeclaration);
            } else {
                self.name();
            }
            if self.eat(T::Colon) {
                self.type_ref();
            }
            self.done(pm, K::ValueParameter);
            self.expect(T::In);
            let rm = self.mark();
            self.expr();
            self.done(rm, K::LoopRange);
            self.leave(saved);
            self.expect(T::RPar);
        }
        let bm = self.mark();
        self.control_body();
        self.done(bm, K::Body);
        self.done(m, K::For);
    }

    fn while_loop(&mut self) {
        let m = self.mark();
        self.bump(); // while
        let cm = self.mark();
        if self.expect(T::LPar) {
            let saved = self.enter(false);
            self.expr();
            self.leave(saved);
            self.expect(T::RPar);
        }
        self.done(cm, K::Condition);
        let bm = self.mark();
        self.control_body();
        self.done(bm, K::Body);
        self.done(m, K::While);
    }

    fn do_while(&mut self) {
        let m = self.mark();
        self.bump(); // do
        let bm = self.mark();
        if !self.at(T::While) {
            self.control_body();
        }
        self.done(bm, K::Body);
        self.eat(T::Semi);
        if self.expect(T::While) {
            let cm = self.mark();
            if self.expect(T::LPar) {
                let saved = self.enter(false);
                self.expr();
                self.leave(saved);
                self.expect(T::RPar);
            }
            self.done(cm, K::Condition);
        }
        self.done(m, K::DoWhile);
    }
}

fn is_use_site_target(s: Soft) -> bool {
    matches!(
        s,
        Soft::Field
            | Soft::File
            | Soft::Property
            | Soft::Get
            | Soft::Set
            | Soft::Receiver
            | Soft::Param
            | Soft::Setparam
            | Soft::Delegate
            | Soft::All
    )
}
