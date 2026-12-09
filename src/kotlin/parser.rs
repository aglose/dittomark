//! The Kotlin parser: tokens in, a flat syntax tree out.
//!
//! Recursive descent, written after the Kotlin compiler's own parser (`KotlinParsing`,
//! `KotlinExpressionParsing`) so that the trees agree with it, function by function: where the
//! compiler decides something with a lookahead or a rollback, this parser decides it the same way.
//! It never fails: what it cannot read becomes an `Error` node and it moves on. It builds nodes in
//! post-order (see `PNode`), which makes "wrap what I just parsed" free and makes giving up on a
//! guess (`a < b` was a comparison, not type arguments) a truncate.
//!
//! One thing the compiler's lexer does differently: it never joins `?.`; its parser joins it into
//! one token where an expression wants it and keeps the `?` and the `.` apart in a type, so that
//! `fun String?.f()`'s receiver is the nullable type `String?`. greenlight's lexer joins `?.` always,
//! and the parser splits the token where a type ends in one (see `split_safe_access`).

use super::syntax::{PNode, K};
use super::lexer::STRAY_BACKTICK;
use super::token::{Soft, Tok, T};

#[derive(Clone, Copy)]
struct Mark {
    node: u32,
    tok: u32,
}

pub struct Parser<'a> {
    toks: &'a mut Vec<Tok>,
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
    /// Above zero inside a parse that may be taken back (type arguments after an expression,
    /// lambda parameters), where tokens must not be split; and always when the caller gave the
    /// tokens read-only.
    speculative: u32,
}

const MAX_DEPTH: u32 = 400;

#[derive(Clone, Copy, PartialEq)]
enum Ctx {
    TopLevel,
    Member,
    Local,
    /// The top level of a script: local declarations, but with accessors (`SCRIPT_TOPLEVEL`).
    ScriptTop,
}

/// Parse a file's tokens into post-order nodes. Returns the number of syntax errors.
///
/// The tokens are left as they are, so a nullable receiver's `?.` stays one token and the receiver
/// type stops before it; use [`parse_mut`] (as `KtWorkspace` does) for the compiler's tree.
pub fn parse(toks: &[Tok], nodes: &mut Vec<PNode>) -> u32 {
    let mut copy = toks.to_vec();
    run(&mut copy, nodes, false, 1)
}

/// Parse a file's tokens into post-order nodes, splitting a `?.` token into `?` and `.` where the
/// compiler's parser reads them apart (the end of a type). Returns the number of syntax errors.
pub fn parse_mut(toks: &mut Vec<Tok>, nodes: &mut Vec<PNode>) -> u32 {
    run(toks, nodes, false, 0)
}

/// [`parse_mut`] for a Kotlin script (`.kts`): `File > Script > Block > statements`, as in PSI.
pub fn parse_script(toks: &mut Vec<Tok>, nodes: &mut Vec<PNode>) -> u32 {
    run(toks, nodes, true, 0)
}

fn run(toks: &mut Vec<Tok>, nodes: &mut Vec<PNode>, script: bool, speculative: u32) -> u32 {
    nodes.clear();
    let end = toks.len().saturating_sub(1);
    let mut p = Parser { toks, pos: 0, end, nodes, errors: 0, depth: 0, no_trailing_lambda: false, newlines: true, speculative };
    p.file(script);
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

    /// The compiler's `EOL_OR_SEMICOLON`: a `;`, or a newline before the current token.
    #[inline(always)]
    fn at_eol_or_semi(&self) -> bool {
        self.at(T::Semi) || self.at(T::Eof) || self.nl()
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

    /// Split the `?.` token at `i` into a `?` and a `.`, as the compiler's lexer has them. Only
    /// where nothing will be taken back: a rollback would leave the split behind.
    fn split_safe_access(&mut self, i: usize) -> bool {
        if self.speculative > 0 || self.kind_at(i) != T::SafeAccess {
            return false;
        }
        let t = self.toks[i];
        self.toks[i] = Tok { start: t.start, end: t.start + 1, kind: T::Quest, aux: t.aux };
        self.toks.insert(i + 1, Tok { start: t.start + 1, end: t.end, kind: T::Dot, aux: 0 });
        self.end += 1;
        true
    }

    /// Split the `!!` token at `i` into two `!`, as the compiler reads a prefix `!!x`.
    fn split_excl_excl(&mut self, i: usize) {
        if self.speculative > 0 || self.kind_at(i) != T::ExclExcl {
            return;
        }
        let t = self.toks[i];
        self.toks[i] = Tok { start: t.start, end: t.start + 1, kind: T::Excl, aux: t.aux };
        self.toks.insert(i + 1, Tok { start: t.start + 1, end: t.end, kind: T::Excl, aux: 0 });
        self.end += 1;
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

    /// Record a syntax error at the current token without consuming it. (As the compiler's
    /// `PsiBuilder`, not twice in a row at the same token.)
    fn error_here(&mut self) {
        if let Some(last) = self.nodes.last() {
            if last.kind == K::Error && last.tok_start == self.pos as u32 && last.tok_end == self.pos as u32 {
                return;
            }
        }
        let m = self.mark();
        self.done(m, K::Error);
        self.errors += 1;
    }

    /// `errorUntil`: one error over the tokens up to a line end, `;`, `{` or `}`.
    fn error_until_eol(&mut self) {
        let m = self.mark();
        while !self.at_eol_or_semi() && !self.at(T::LBrace) && !self.at(T::RBrace) {
            self.bump();
        }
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

    /// The compiler's `errorWithRecovery` for a missing token: an error that takes the current
    /// token with it unless the token is one a caller is waiting for (a brace, one of `stop`, or
    /// with `eol` the end of the line).
    fn error_recover(&mut self, stop: &[T], eol: bool) {
        let k = self.kind();
        if stop.contains(&k) || matches!(k, T::LBrace | T::RBrace | T::Eof) || (eol && (k == T::Semi || self.nl())) {
            self.error_here();
        } else {
            self.error_bump();
        }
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
        if self.kind_at(j) == T::Lt {
            j = self.skip_group(j);
        }
        while self.kind_at(j) == T::Dot && self.kind_at(j + 1) == T::Ident {
            j += 2;
            if self.kind_at(j) == T::Lt {
                j = self.skip_group(j);
            }
        }
        if self.kind_at(j) == T::LPar && !matches!(self.kind_at(j + 1), T::Val | T::Var) {
            j = self.skip_group(j);
        }
        j
    }

    /// The index just past any modifiers and annotations starting at `i` (`parseModifierList`
    /// with nothing that makes a modifier word a name).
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
                    if s.is_modifier() && self.kind_at(i + 1) != T::Eof {
                        i += 1;
                    } else if s == Soft::Context && self.kind_at(i + 1) == T::LPar {
                        i = self.skip_group(i + 1);
                    } else {
                        return i;
                    }
                }
                T::Fun if self.kind_at(i + 1) == T::Interface => i += 1,
                // `in` is one of the compiler's modifier keywords too.
                T::In if self.kind_at(i + 1) != T::Eof => i += 1,
                _ => return i,
            }
        }
    }

    /// Whether a declaration starts here: modifiers and annotations, then what
    /// `parseCommonDeclaration` (and, in a class body, `parseMemberDeclarationRest`) accepts.
    fn at_declaration(&self, ctx: Ctx) -> bool {
        let i = self.skip_modifiers(self.pos);
        match self.kind_at(i) {
            T::Val | T::Var | T::Class | T::Interface | T::TypeAlias | T::Fun => true,
            // In a block, `object :` and `object {` are object literals, whatever is in front.
            T::Object => !matches!(ctx, Ctx::Local | Ctx::ScriptTop) || !matches!(self.kind_at(i + 1), T::Colon | T::LBrace),
            // `(val a, var b) = …`, name-based destructuring.
            T::LPar | T::LBracket => matches!(self.kind_at(i + 1), T::Val | T::Var),
            T::Ident if ctx == Ctx::Member => {
                let s = self.soft_at(i);
                s == Soft::Constructor || s == Soft::Init
            }
            _ => false,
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

    fn file(&mut self, script: bool) {
        let m = self.mark();
        // `parsePreamble`. Before a `package`, every annotation is a file annotation (one without
        // `file:` is an error), and modifiers are the directive's own. Without one, only
        // `@file:` annotations are; the rest belongs to the first declaration.
        let before_package = self.kind_at(self.skip_modifiers(self.pos)) == T::Package;
        let fm = self.mark();
        let mut any = false;
        while self.at(T::At) && (before_package || (self.soft_at(self.pos + 1) == Soft::File && self.nth(2) == T::Colon)) {
            let b = self.pos;
            self.annotation(false);
            if self.pos == b {
                break;
            }
            any = true;
        }
        if any {
            self.done(fm, K::FileAnnotationList);
        }
        if before_package {
            let pm = self.mark();
            self.modifiers();
            self.bump(); // package
            self.package_name();
            self.eat(T::Semi);
            self.done(pm, K::PackageDirective);
        }
        let im = self.mark();
        let mut any = false;
        while self.at_soft(Soft::Import) {
            self.import_directive();
            any = true;
        }
        if any {
            self.done(im, K::ImportList);
        }
        if script {
            // `KtScript > KtBlockExpression`: the script's statements, as a block.
            let sm = self.mark();
            let bm = self.mark();
            self.statements(Ctx::ScriptTop, T::Eof);
            while !self.at(T::Eof) {
                self.error_bump();
                self.statements(Ctx::ScriptTop, T::Eof);
            }
            self.done(bm, K::Block);
            self.done(sm, K::Script);
        } else {
            self.statements(Ctx::TopLevel, T::Eof);
            // Whatever is left (an unmatched `}`) is an error, but must still be consumed.
            while !self.at(T::Eof) {
                self.error_bump();
                self.statements(Ctx::TopLevel, T::Eof);
            }
        }
        self.done(m, K::File);
    }

    /// The compiler's `DECLARATION_FIRST`: a keyword that starts a declaration.
    fn at_declaration_keyword(&self) -> bool {
        matches!(self.kind(), T::TypeAlias | T::Interface | T::Class | T::Object | T::Fun | T::Val | T::Var | T::Package)
            || (self.at(T::Ident) && matches!(self.soft(), Soft::Init | Soft::Get | Soft::Set | Soft::Constructor))
    }

    /// `parsePackageName`: names separated by dots, on one line. A name with a line break before
    /// it ends the directive (with an error); a dot may start a line.
    fn package_name(&mut self) {
        loop {
            if self.nl() {
                self.error_here();
                return;
            }
            if self.at(T::Dot) {
                self.error_bump();
                continue;
            }
            if self.at(T::Unknown) && self.toks[self.pos].aux & 0x7f == STRAY_BACKTICK && self.adjacent(self.pos) && self.toks[self.pos - 1].kind == T::Dot {
                // A stray backtick right after a dot is passed over without an error in the
                // compiler's tree (seen, not explained: `package foo.``.Bar` has its error at the
                // second backtick, `package foo.`.Bar` an empty one before the second dot).
                self.bump();
            }
            if !self.eat(T::Ident) {
                self.error_recover(&[T::Dot], true);
            }
            if !self.eat(T::Dot) {
                return;
            }
        }
    }

    /// `parseImportDirective`: `import a.b.C`, `import a.b.*`, `import a.b.C as D`, on one line.
    fn import_directive(&mut self) {
        let dm = self.mark();
        self.bump(); // import
        if self.nl() {
            self.error_here();
            self.done(dm, K::ImportDirective);
            return;
        }
        if !self.at(T::Ident) {
            while !self.at_eol_or_semi() {
                self.error_bump();
            }
            self.done(dm, K::ImportDirective);
            self.eat(T::Semi);
            return;
        }
        self.bump();
        while self.at(T::Dot) && self.nth(1) != T::Mul {
            self.bump();
            if self.nl() {
                self.error_here();
                self.done(dm, K::ImportDirective);
                return;
            }
            if !self.eat(T::Ident) {
                self.error_recover(&[T::As, T::Dot], true);
            }
        }
        if self.at(T::Dot) {
            self.bump();
            self.bump(); // *
        }
        if self.at(T::As) {
            self.bump();
            if self.nl() {
                self.error_here();
                self.done(dm, K::ImportDirective);
                return;
            }
            if self.at(T::Ident) {
                self.leaf(K::Name);
            } else {
                self.error_recover(&[T::Semi], false);
            }
        }
        self.eat(T::Semi);
        self.done(dm, K::ImportDirective);
    }

    // ---- Statements --------------------------------------------------------------------------

    /// Statements up to (not including) `until`, separated by newlines or semicolons.
    fn statements(&mut self, ctx: Ctx, until: T) {
        if ctx != Ctx::TopLevel {
            self.block_statements(ctx);
            return;
        }
        loop {
            while self.eat(T::Semi) {}
            let k = self.kind();
            if k == until || k == T::Eof || (until == T::Eof && k == T::RBrace) {
                break;
            }
            if k == T::RBrace {
                // A `}` that isn't ours: let whoever is waiting for it have it. (Any other closer
                // is an error the statements skip, as in the compiler.)
                break;
            }
            let before = self.pos;
            // (`parseTopLevelDeclaration` one after the other: nothing has to separate two
            // declarations, `val v = 1; fun f() {}` having its `;` in the property.)
            self.statement(ctx);
            if self.pos == before {
                self.error_bump();
            }
        }
    }

    /// `parseStatements`: the statements of a block, a lambda or a script, up to its `}`.
    fn block_statements(&mut self, ctx: Ctx) {
        while self.eat(T::Semi) {}
        while !self.at(T::Eof) && !self.at(T::RBrace) {
            let before = self.pos;
            if !self.at_statement_first() {
                self.error_bump();
            }
            if self.at_statement_first() {
                self.statement(ctx);
            }
            if self.at(T::Semi) {
                while self.eat(T::Semi) {}
            } else if self.at(T::RBrace) {
                break;
            } else if ctx != Ctx::ScriptTop && !self.nl() && !self.at(T::Eof) {
                // "Use ';' to separate expressions on the same line".
                if self.at_statement_keyword() {
                    self.error_here();
                } else {
                    self.error_until_eol();
                }
            }
            if self.pos == before {
                self.error_bump();
            }
        }
    }

    /// The compiler's `STATEMENT_FIRST`: an expression's first token, a declaration keyword or a
    /// modifier.
    fn at_statement_first(&self) -> bool {
        self.at_expr_first() || matches!(self.kind(), T::Val | T::Var | T::Class | T::Interface | T::TypeAlias | T::In)
    }

    /// A hard keyword that may start a statement (`STATEMENT_NEW_LINE_QUICK_RECOVERY_SET`).
    fn at_statement_keyword(&self) -> bool {
        matches!(
            self.kind(),
            T::Fun
                | T::Val
                | T::Var
                | T::Interface
                | T::Class
                | T::TypeAlias
                | T::This
                | T::Super
                | T::If
                | T::When
                | T::Try
                | T::Object
                | T::Throw
                | T::Return
                | T::Break
                | T::Continue
                | T::For
                | T::While
                | T::Do
                | T::Null
                | T::True
                | T::False
        )
    }

    /// What `parseTopLevelDeclaration` / `parseMemberDeclaration` make of what is no declaration:
    /// the modifiers (a modifier list), then a block read as a function (`{ … }` and the
    /// modifiers before it), a second import list (at the top level), or an error of one token
    /// ("Expecting a top level declaration" / "Expecting member declaration"). So `if (a) {}` at
    /// the top level of a file is four errors and a nameless function.
    fn not_a_declaration(&mut self, top_level: bool) {
        let m = self.mark();
        if self.skip_modifiers(self.pos) > self.pos {
            self.modifiers();
        }
        if self.at(T::LBrace) {
            self.error_here();
            self.block();
            self.done(m, K::Fun);
            return;
        }
        if top_level && self.at_soft(Soft::Import) {
            // "Imports are only allowed in the beginning of file": a second import list.
            self.error_here();
            let im = self.mark();
            while self.at_soft(Soft::Import) {
                self.import_directive();
            }
            self.done(im, K::ImportList);
            return;
        }
        if top_level {
            if self.at(T::Eof) {
                self.error_here();
            } else {
                self.error_bump();
            }
        } else {
            self.error_recover(&[], false);
        }
    }

    /// `parseStatement`: a declaration, or else an expression (a script's in a
    /// `ScriptInitializer`).
    fn statement(&mut self, ctx: Ctx) {
        if self.at_declaration(ctx) {
            self.declaration(ctx);
            return;
        }
        if ctx == Ctx::TopLevel {
            self.not_a_declaration(true);
            return;
        }
        if !self.at_expr_first() {
            self.error_bump();
            return;
        }
        if ctx == Ctx::ScriptTop {
            let m = self.mark();
            self.block_level_expression();
            self.done(m, K::ScriptInitializer);
        } else {
            self.block_level_expression();
        }
    }

    /// `parseBlockLevelExpression`: annotations followed by a line break annotate the whole
    /// statement; on the same line, only the expression they touch (see `prefix`).
    fn block_level_expression(&mut self) {
        if self.at(T::At) {
            let m = self.mark();
            let errors = self.errors;
            self.annotations();
            if !self.nl() {
                self.rollback(m, errors);
                self.expr();
                return;
            }
            self.block_level_expression();
            self.done(m, K::Annotated);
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
        self.modifiers_except(&[])
    }

    /// `parseModifierList(noModifiersBefore)`: a modifier word followed by one of `name_before`
    /// is a name, not a modifier.
    fn modifiers_except(&mut self, name_before: &[T]) -> u64 {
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
                    let next = self.nth(1);
                    if s.is_modifier() && next != T::Eof && !name_before.contains(&next) {
                        seen |= 1u64 << (s as u8);
                        self.bump();
                    } else if s == Soft::Context && next == T::LPar {
                        self.context_receivers();
                    } else {
                        break;
                    }
                }
                T::Fun if self.nth(1) == T::Interface => self.bump(),
                T::In if self.nth(1) != T::Eof && !name_before.contains(&self.nth(1)) => self.bump(),
                _ => break,
            }
            any = true;
        }
        if any {
            self.done(m, K::ModifierList);
        }
        seen
    }

    /// `context(…)`: context parameters (`name: Type`) or receivers (`Type`). (The compiler's
    /// `CONTEXT_PARAMETER_LIST`, also known as `CONTEXT_RECEIVER_LIST`; a receiver's
    /// `CONTEXT_RECEIVER` wrapper is not a node here.)
    fn context_receivers(&mut self) {
        let m = self.mark();
        self.bump(); // context
        self.bump(); // (
        let saved = self.enter(false);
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
        self.leave(saved);
        self.expect(T::RPar);
        self.done(m, K::ContextReceiverList);
    }

    /// `parseAnnotations`: any number of annotations. Whether there were any.
    fn annotations(&mut self) -> bool {
        let mut any = false;
        while self.at(T::At) {
            let before = self.pos;
            self.annotation(false);
            if self.pos == before {
                break;
            }
            any = true;
        }
        any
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
            let saved = self.enter(false);
            while !self.at(T::RBracket) && !self.at(T::Eof) {
                let before = self.pos;
                let em = self.mark();
                self.annotation_body(in_type);
                self.done(em, K::AnnotationEntry);
                if self.pos == before {
                    self.error_bump();
                }
            }
            self.leave(saved);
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

    /// The callee type (with its type arguments, inside the user type as in PSI) and arguments.
    fn annotation_body(&mut self, in_type: bool) {
        let tm = self.mark();
        if self.at(T::Ident) {
            self.user_type();
        } else {
            self.error_here();
        }
        self.done(tm, K::TypeReference);
        if self.at(T::LPar) && !matches!(self.nth(1), T::Val | T::Var) && !(in_type && !self.adjacent(self.pos)) {
            self.value_args();
        }
    }

    // ---- Declarations ------------------------------------------------------------------------

    fn declaration(&mut self, ctx: Ctx) {
        let m = self.mark();
        let mods = self.modifiers();
        match self.kind() {
            T::Class | T::Interface => self.class(m, mods),
            T::Object => {
                // A declaration's object needs a name, unless it is a companion.
                let companion = mods & (1u64 << (Soft::Companion as u8)) != 0;
                self.object(m, true, !companion)
            }
            T::Fun => self.function(m),
            T::Val | T::Var | T::LPar | T::LBracket => self.property(m, ctx),
            T::TypeAlias => self.type_alias(m),
            T::Ident if self.soft() == Soft::Constructor => self.secondary_constructor(m),
            T::Ident if self.soft() == Soft::Init => {
                self.bump();
                if self.at(T::LBrace) {
                    self.block();
                } else {
                    self.error_here();
                }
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

    /// `parseClassOrObject` for a class or interface.
    fn class(&mut self, m: Mark, mods: u64) {
        self.bump(); // class | interface
        self.name();
        self.class_rest(m, mods, K::Class, true);
    }

    /// An object declaration (`named`; `name_required` unless a companion) or the object of an
    /// object literal.
    fn object(&mut self, m: Mark, named: bool, name_required: bool) {
        self.bump(); // object
        if self.at(T::Ident) {
            if named {
                self.leaf(K::Name);
            } else {
                // "An object expression cannot bind a name".
                self.error_bump();
            }
        } else if name_required {
            // "Name expected".
            const STOP: &[T] = &[T::Lt, T::LPar, T::Colon, T::LBrace, T::TypeAlias, T::Interface, T::Class, T::Object, T::Fun, T::Val, T::Var, T::Package];
            self.error_recover(STOP, false);
        }
        self.class_rest(m, 0, K::ObjectDeclaration, named);
    }

    fn class_rest(&mut self, m: Mark, mods: u64, kind: K, optional_body: bool) {
        let type_params = self.at(T::Lt);
        if type_params {
            self.type_params();
        }
        // The primary constructor: `(…)`, or modifiers and `constructor(…)`. Modifiers followed
        // by anything else are not the class's: it has ended.
        let j = self.skip_modifiers(self.pos);
        let ctor_keyword = self.kind_at(j) == T::Ident && self.soft_at(j) == Soft::Constructor;
        if j > self.pos && !(ctor_keyword || matches!(self.kind_at(j), T::LPar | T::LBrace | T::Colon)) {
            self.done(m, kind);
            return;
        }
        if j > self.pos || ctor_keyword || self.at(T::LPar) {
            let cm = self.mark();
            if j > self.pos {
                self.modifiers();
            }
            if ctor_keyword {
                self.bump();
            }
            if self.at(T::LPar) {
                // (`LBRACE_RBRACE_SET`.)
                self.value_params(false, &[T::LBrace, T::RBrace], false);
            } else {
                self.error_here();
            }
            self.done(cm, K::PrimaryConstructor);
        }
        if self.at(T::Colon) {
            self.bump();
            self.super_types();
        }
        if self.at_soft(Soft::Where) {
            // (An object's where clause is an error too.)
            self.where_clause(type_params && kind == K::Class);
        }
        if self.at(T::LBrace) {
            self.class_body(mods & (1u64 << (Soft::Enum as u8)) != 0);
        } else if !optional_body {
            let bm = self.mark();
            self.error_here();
            self.done(bm, K::ClassBody);
        }
        self.done(m, kind);
    }

    fn super_types(&mut self) {
        let m = self.mark();
        loop {
            while self.at(T::Comma) {
                self.error_bump();
            }
            let em = self.mark();
            let before = self.pos;
            self.type_ref();
            if self.at_soft(Soft::By) {
                self.bump();
                let saved = std::mem::replace(&mut self.no_trailing_lambda, true);
                self.expr();
                self.no_trailing_lambda = saved;
                self.done(em, K::DelegatedSuperTypeEntry);
            } else if self.at(T::LPar) {
                self.value_args();
                self.done(em, K::SuperTypeCallEntry);
            } else {
                self.done(em, K::SuperTypeEntry);
            }
            if self.pos == before || !self.eat(T::Comma) {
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
            if self.at_soft(Soft::Companion) && self.nth(1) == T::LBrace {
                // `companion { … }` (a preview of Kotlin 2.3): not a declaration.
                let cm = self.mark();
                self.modifiers();
                self.class_body(false);
                self.done(cm, K::CompanionBlock);
            } else if self.at_declaration(Ctx::Member) {
                self.declaration(Ctx::Member);
            } else {
                self.not_a_declaration(false);
            }
            if self.pos == before {
                self.error_bump();
            }
        }
        self.leave(saved);
        self.expect(T::RBrace);
        self.done(m, K::ClassBody);
    }

    /// `parseEnumEntries`: entries up to the `;` that ends them. Each entry takes the `,` after
    /// it, and the last one the `;` too, as in PSI.
    fn enum_entries(&mut self) {
        while !self.at(T::RBrace) && !self.at(T::Eof) {
            let m = self.mark();
            let errors = self.errors;
            // A modifier word followed by `,`, `;` or `}` is an entry's name.
            self.modifiers_except(&[T::Comma, T::Semi, T::RBrace]);
            if !(self.at(T::Ident) && !matches!(self.soft(), Soft::Init | Soft::Constructor)) {
                self.rollback(m, errors);
                self.eat(T::Semi);
                return;
            }
            self.leaf(K::Name);
            if self.at(T::LPar) {
                self.value_args();
            }
            if self.at(T::LBrace) {
                self.class_body(false);
            }
            let comma = self.eat(T::Comma);
            let semi = self.eat(T::Semi);
            self.done(m, K::EnumEntry);
            if semi || !comma {
                return;
            }
        }
    }

    fn type_params(&mut self) {
        let m = self.mark();
        self.bump(); // <
        let saved = self.enter(false);
        loop {
            while self.at(T::Comma) {
                self.error_bump();
            }
            if self.at(T::Gt) || self.at(T::Eof) {
                break;
            }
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
                } else if (self.at(T::In) || (self.at(T::Ident) && self.soft().is_modifier())) && !matches!(self.nth(1), T::Gt | T::Comma | T::Colon | T::Eof) {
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
            if self.pos == before {
                self.error_bump();
            }
            if !self.eat(T::Comma) {
                break;
            }
        }
        self.leave(saved);
        self.expect(T::Gt);
        self.done(m, K::TypeParameterList);
    }

    /// `parseTypeConstraintsGuarded`: a where clause, inside an error when there are no type
    /// parameters it could constrain.
    fn where_clause(&mut self, allowed: bool) {
        let m = self.mark();
        self.type_constraints();
        if !allowed {
            self.done(m, K::Error);
            self.errors += 1;
        }
    }

    /// `where T : A, U : B`. The list starts after `where`, as in PSI.
    fn type_constraints(&mut self) {
        self.bump(); // where
        let m = self.mark();
        loop {
            while self.at(T::Comma) {
                self.error_bump();
            }
            let cm = self.mark();
            self.annotations();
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

    /// `( param, … )` of a function or constructor (`valueParameterLoop`).
    ///
    /// A missing `)` is an error that takes the token there with it, unless it is one of
    /// `follow` (the declaration's recovery set; `eol`: or the end of the line).
    fn value_params(&mut self, type_optional: bool, follow: &[T], eol: bool) {
        let m = self.mark();
        self.bump(); // (
        let saved = self.enter(false);
        if !self.at(T::RPar) && !follow.contains(&self.kind()) {
            loop {
                let before = self.pos;
                if self.at(T::RPar) || self.at(T::Eof) {
                    break;
                }
                self.value_param(type_optional);
                if self.eat(T::Comma) {
                    continue;
                }
                if self.at(T::Colon) && self.pos != before {
                    // Recovery for `x: A : B`: the parameter reports it.
                    continue;
                }
                if !self.at(T::RPar) {
                    self.error_here();
                }
                let k = self.kind();
                let first = matches!(k, T::Ident | T::LBracket | T::Val | T::Var | T::In);
                if !first || self.pos == before {
                    break;
                }
            }
        }
        if !self.eat(T::RPar) {
            self.error_recover(follow, eol);
        }
        self.leave(saved);
        self.done(m, K::ValueParameterList);
    }

    /// `parseValueParameter`: modifiers, `val`/`var`, name, `: Type`, `= default`.
    fn value_param(&mut self, type_optional: bool) {
        let pm = self.mark();
        self.modifiers_except(&[T::Comma, T::Colon, T::Eq, T::RPar]);
        if self.at(T::Val) || self.at(T::Var) {
            self.bump();
        }
        if self.at(T::Comma) || self.at(T::RPar) {
            self.error_here();
        } else if self.at(T::Ident) && self.nth(1) == T::Lt {
            // `fun foo(Array<String>)`: a type where the name should be.
            self.error_here();
            self.type_ref();
        } else if self.at(T::Colon) {
            self.error_here();
            self.bump();
            self.type_ref();
        } else {
            if self.at(T::Ident) {
                self.leaf(K::Name);
            } else {
                self.error_recover(&[T::Colon, T::Eq, T::Comma, T::RPar, T::Val, T::Var], false);
            }
            if self.eat(T::Colon) {
                self.type_ref();
            } else if !type_optional {
                self.error_recover(&[T::Colon, T::Eq, T::Comma, T::RPar, T::Val, T::Var], false);
            }
        }
        if self.eat(T::Eq) {
            self.expr();
        }
        self.done(pm, K::ValueParameter);
    }

    /// The receiver type of a function or property, when lookahead found the dot that ends it.
    fn receiver(&mut self) {
        if let Some(mut dot) = self.receiver_dot() {
            // `fun T?.foo()`: the `?.` before the name is the receiver's `?` and the dot.
            if self.split_safe_access(dot) {
                dot += 1;
            }
            let saved_end = self.end;
            self.end = dot;
            let tm = self.mark();
            self.type_ref_contents(false);
            self.end = saved_end;
            while self.pos < dot {
                // Tokens the type didn't take; shouldn't happen in valid code.
                self.error_bump();
            }
            self.done(tm, K::TypeReference);
            self.bump(); // . or ?.
        }
    }

    /// `parseFunction`.
    fn function(&mut self, m: Mark) {
        self.bump(); // fun
        if self.at(T::RBrace) {
            self.error_here();
            self.done(m, K::Fun);
            return;
        }
        let mut type_params = false;
        if self.at(T::Lt) {
            self.type_params();
            type_params = true;
        }
        self.receiver();
        if self.at(T::Ident) {
            self.leaf(K::Name);
        } else if !matches!(self.kind(), T::Lt | T::LPar | T::RPar | T::Colon | T::Eq) {
            const STOP: &[T] = &[T::Lt, T::LPar, T::RPar, T::Colon, T::Eq, T::Package, T::Class, T::Interface, T::Fun, T::Val, T::Var, T::TypeAlias, T::Object];
            self.error_recover(STOP, false);
        }
        if self.at(T::Lt) {
            self.type_params();
            type_params = true;
        }
        if self.at(T::LPar) {
            // (`VALUE_PARAMETERS_FOLLOW_SET`.)
            self.value_params(true, &[T::Eq, T::LBrace, T::RBrace, T::Semi, T::RPar], false);
        } else {
            self.error_here();
        }
        if self.eat(T::Colon) {
            self.type_ref();
        }
        let contract = self.contract();
        if self.at_soft(Soft::Where) {
            self.where_clause(type_params);
        }
        if !contract {
            self.contract();
        }
        if self.at(T::Semi) {
            // A function without a body takes the `;` that ends it.
            self.bump();
        } else if self.at(T::Eq) || self.at(T::LBrace) {
            self.function_body();
        }
        self.done(m, K::Fun);
    }

    /// `parseFunctionBody`: a block, or `= expression` (and the `;` after it).
    fn function_body(&mut self) {
        if self.at(T::LBrace) {
            self.block();
        } else if self.eat(T::Eq) {
            self.expr();
            self.eat(T::Semi);
        } else {
            self.error_here();
        }
    }

    /// `contract [effect, …]` after a function's signature (`parseFunctionContract`).
    fn contract(&mut self) -> bool {
        if !self.at_soft(Soft::Contract) {
            return false;
        }
        self.bump();
        let m = self.mark();
        let saved = self.enter(true);
        if self.expect(T::LBracket) {
            loop {
                if self.at(T::Comma) {
                    self.error_bump();
                }
                if self.at(T::RBracket) || self.at(T::Eof) {
                    break;
                }
                let em = self.mark();
                self.expr();
                self.done(em, K::ContractEffect);
                if !self.eat(T::Comma) {
                    break;
                }
            }
            self.expect(T::RBracket);
        }
        self.leave(saved);
        self.done(m, K::ContractEffectList);
        true
    }

    /// `parseProperty`: a property, or a destructuring declaration.
    fn property(&mut self, m: Mark, ctx: Ctx) {
        let short = self.at(T::Val) || self.at(T::Var);
        if short {
            self.bump();
        }
        let type_params = self.at(T::Lt);
        if type_params {
            self.type_params();
        }
        let mut kind = K::Property;
        let errors = self.errors;
        let receiver = (!(self.at(T::LPar) || self.at(T::LBracket)) || self.receiver_dot().is_some()) && {
            let before = self.pos;
            self.receiver();
            self.pos != before
        };
        let name_next_line = self.nl() || self.at(T::Eof);
        let before_name = self.mark();
        let multi = self.at(T::LPar) || self.at(T::LBracket);
        if multi {
            let em = self.mark();
            self.destructuring_entries(if short { Destructure::Short } else { Destructure::Full });
            if matches!(ctx, Ctx::TopLevel | Ctx::Member) {
                // "Destructuring declarations are only allowed for local variables/values": the
                // compiler puts the entries in an error.
                self.done(em, K::Error);
                self.errors += 1;
            }
            kind = K::DestructuringDeclaration;
        } else {
            self.name();
        }
        let typed = self.eat(T::Colon);
        if typed {
            self.type_ref();
        }
        if self.at_soft(Soft::Where) {
            self.where_clause(type_params);
        }
        let assigned = if self.eat(T::Eq) {
            self.expr();
            true
        } else if self.at_soft(Soft::By) {
            let dm = self.mark();
            self.bump();
            self.expr();
            self.done(dm, K::PropertyDelegate);
            true
        } else {
            false
        };
        if !assigned && name_next_line && !typed && !receiver {
            // A name on the next line is not this declaration's: it belongs to what follows.
            if !multi || short {
                self.rollback(before_name, errors);
                self.error_here();
            }
            self.done(m, kind);
            return;
        }
        if matches!(ctx, Ctx::TopLevel | Ctx::Member | Ctx::ScriptTop) {
            // A property that is not local takes a `;` after it (even on the next line); then,
            // unless the `;` ends its line, its accessors.
            let saved = self.enter(true);
            let semi_line = self.eat(T::Semi) && self.nl();
            if !semi_line {
                let mut seen = 0u8;
                while let Some(bit) = self.accessor(seen) {
                    seen |= bit;
                }
                if !(self.at_eol_or_semi() || self.at(T::RBrace)) {
                    // "Property getter or setter expected": the rest of the line, up to a
                    // declaration, is an error inside the property.
                    if self.pos == 0 || self.toks[self.pos - 1].kind != T::Semi {
                        let em = self.mark();
                        while !(self.at_eol_or_semi() || self.at(T::LBrace) || self.at(T::RBrace) || self.at_declaration_keyword()) {
                            self.bump();
                        }
                        self.done(em, K::Error);
                        self.errors += 1;
                    }
                } else {
                    self.eat(T::Semi);
                }
            }
            self.leave(saved);
        }
        self.done(m, kind);
    }

    /// `parsePropertyComponent`: a getter or setter (`get() = …`, `private set`), each at most
    /// once. Returns which one it was.
    fn accessor(&mut self, seen: u8) -> Option<u8> {
        let j = self.skip_modifiers(self.pos);
        let bit = match (self.kind_at(j), self.soft_at(j)) {
            (T::Ident, Soft::Get) => 1,
            (T::Ident, Soft::Set) => 2,
            _ => return None,
        };
        if seen & bit != 0 {
            return None;
        }
        let am = self.mark();
        self.modifiers();
        self.bump(); // get | set
        if !self.at(T::LPar) {
            // Without parentheses, an accessor has no body: it must be followed by the end of
            // the property (a line break, `;`, `}`) or another accessor.
            let k = self.kind();
            let end = self.at_eol_or_semi()
                || k == T::RBrace
                || k == T::At
                || (k == T::Ident && (self.soft().is_modifier() || matches!(self.soft(), Soft::Get | Soft::Set | Soft::Field)));
            if end {
                self.done(am, K::PropertyAccessor);
                return Some(bit);
            }
            self.error_here();
        }
        let saved = self.enter(false);
        let pm = self.mark();
        if self.expect(T::LPar) {
            if bit == 2 && !self.at(T::RPar) {
                let vm = self.mark();
                self.modifiers_except(&[T::Comma, T::Colon, T::RPar]);
                self.name();
                if self.eat(T::Colon) {
                    self.type_ref();
                }
                self.done(vm, K::ValueParameter);
                self.eat(T::Comma);
            }
            while !self.at(T::RPar) && !self.at(T::Eof) && !self.at(T::LBrace) && !self.at(T::Eq) && !self.at(T::Colon) {
                self.error_bump();
            }
            self.eat(T::RPar);
        }
        self.done(pm, K::ValueParameterList);
        self.leave(saved);
        if self.eat(T::Colon) {
            self.type_ref();
        }
        self.contract();
        self.function_body();
        self.done(am, K::PropertyAccessor);
        Some(bit)
    }

    /// `parseMultiDeclarationEntry`: `(a, b: Int, _)` in a destructuring declaration, a `for` or a
    /// lambda parameter; `(val a, var b = c)` in the full form.
    fn destructuring_entries(&mut self, mode: Destructure) {
        let close = if self.at(T::LBracket) { T::RBracket } else { T::RPar };
        self.bump(); // ( or [
        let saved = self.enter(false);
        loop {
            if self.at(T::Comma) {
                self.error_bump();
                continue;
            }
            if self.at(close) || self.at(T::Eof) {
                break;
            }
            let before = self.pos;
            let em = self.mark();
            match mode {
                Destructure::Short => {
                    self.modifiers_except(&[T::Comma, T::RPar, T::RBracket, T::Colon, T::Eq]);
                }
                Destructure::Full => {
                    if !(self.eat(T::Val) || self.eat(T::Var)) {
                        self.error_here();
                    }
                }
                Destructure::ValOnly => {
                    if !self.eat(T::Val) {
                        self.error_here();
                    }
                }
            }
            self.name();
            if self.eat(T::Colon) {
                self.type_ref();
            }
            if close == T::RPar && self.eat(T::Eq) {
                // Name-based destructuring renames: `(val a = x)`.
                if self.at(T::Ident) {
                    self.leaf(K::NameRef);
                } else {
                    self.error_here();
                }
            }
            self.done(em, K::DestructuringEntry);
            if self.pos == before {
                self.error_bump();
            }
            if !self.eat(T::Comma) {
                break;
            }
        }
        self.leave(saved);
        self.expect(close);
    }

    fn type_alias(&mut self, m: Mark) {
        self.bump();
        self.name();
        if self.at(T::Lt) {
            self.type_params();
        }
        if self.at_soft(Soft::Where) {
            // "Type alias parameters can't have bounds".
            self.where_clause(false);
        }
        self.expect(T::Eq);
        self.type_ref();
        self.eat(T::Semi);
        self.done(m, K::TypeAlias);
    }

    fn secondary_constructor(&mut self, m: Mark) {
        self.bump(); // constructor
        if self.at(T::LPar) {
            // (`VALUE_ARGS_RECOVERY_SET`.)
            self.value_params(false, &[T::LBrace, T::Semi, T::RPar, T::RBrace], true);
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
        self.type_ref_contents(true);
        self.done(m, K::TypeReference);
    }

    /// `parseTypeRefContents`: modifiers and annotations, then the type element.
    fn type_ref_contents(&mut self, intersections: bool) {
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
        self.type_element(intersections);
        self.depth -= 1;
    }

    /// A type without leading modifiers: a name, a function type, a parenthesised type; then any
    /// `?`, `& Other`, or a function type it is the receiver of. As in PSI, a function type holds
    /// its context receivers, and its receiver is a `TypeReference` in a `FunctionTypeReceiver`.
    fn type_element(&mut self, intersections: bool) {
        let cm = self.mark();
        let context = self.at_soft(Soft::Context) && self.nth(1) == T::LPar;
        if context {
            self.context_receivers();
        }
        let tm = self.mark();
        let mut function_type = false;
        match self.kind() {
            T::LPar => {
                let after = self.skip_group(self.pos);
                if self.kind_at(after) == T::Arrow {
                    self.function_type_rest(cm);
                    function_type = true;
                } else {
                    // A parenthesised type: no node of its own.
                    self.bump();
                    self.type_ref_contents(true);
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
                // "Type expected".
                const STOP: &[T] = &[
                    T::Eq, T::Comma, T::Gt, T::RBracket, T::Dot, T::RPar, T::Semi,
                    T::TypeAlias, T::Interface, T::Class, T::Object, T::Fun, T::Val, T::Var, T::Package,
                ];
                self.error_recover(STOP, false);
                return;
            }
        }
        // `?`s (a `?.` here is a `?` and the dot of a function type's receiver).
        loop {
            if self.at(T::Quest) {
                self.bump();
                self.done(tm, K::NullableType);
            } else if self.at(T::SafeAccess) && self.nth(1) == T::LPar && self.split_safe_access(self.pos) {
                continue;
            } else {
                break;
            }
        }
        let mut intersection = false;
        if intersections && self.at(T::And) {
            self.done(tm, K::TypeReference);
            self.bump();
            self.type_ref();
            self.done(tm, K::IntersectionType);
            intersection = true;
        }
        if !function_type && !intersection {
            if self.at(T::Dot) && self.nth(1) == T::LPar {
                self.done(tm, K::TypeReference);
                self.done(tm, K::FunctionTypeReceiver);
                self.bump(); // .
                self.function_type_rest(cm);
            } else if self.at(T::SafeAccess) && self.nth(1) == T::LPar {
                // `A?.(B) -> C` where the token could not be split (a speculative parse).
                self.bump();
                self.done(tm, K::FunctionTypeReceiver);
                self.function_type_rest(cm);
            } else if context {
                self.error_here();
            }
        }
    }

    /// `(params) -> Return`, closing a `FunctionType` that starts at `m`.
    fn function_type_rest(&mut self, m: Mark) {
        self.function_type_params();
        self.expect(T::Arrow);
        self.type_ref();
        self.done(m, K::FunctionType);
    }

    fn function_type_params(&mut self) {
        let m = self.mark();
        self.bump(); // (
        let saved = self.enter(false);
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
        self.leave(saved);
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
        let saved = self.enter(false);
        while !self.at(T::Gt) && !self.at(T::Eof) {
            let before = self.pos;
            let pm = self.mark();
            // Variance: `in T`, `out T`.
            let mm = self.mark();
            if self.at(T::In) || (self.at_soft(Soft::Out) && !matches!(self.nth(1), T::Comma | T::Gt | T::Dot | T::Lt | T::Quest)) {
                self.bump();
                self.done(mm, K::ModifierList);
            }
            if self.at(T::Mul) {
                self.bump();
            } else {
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
        self.leave(saved);
        self.expect(T::Gt);
        self.done(m, K::TypeArgumentList);
    }

    /// `<…>` after an expression is type arguments only if it parses as them; otherwise it was a
    /// comparison, and we put everything back.
    fn try_type_args(&mut self) -> bool {
        let m = self.mark();
        let errors = self.errors;
        self.speculative += 1;
        self.type_args();
        self.speculative -= 1;
        if self.errors != errors {
            self.rollback(m, errors);
            return false;
        }
        true
    }

    // ---- Expressions -------------------------------------------------------------------------

    /// `parseExpression`: nothing (an error) unless an expression can start here.
    fn expr(&mut self) {
        if !self.at_expr_first() {
            self.error_here();
            return;
        }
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
                    self.type_ref_no_intersection();
                    self.done(m, K::BinaryWithType);
                }
                6 if k == T::Is || k == T::NotIs => {
                    self.type_ref_no_intersection();
                    self.done(m, K::IsExpr);
                }
                _ => {
                    self.binary(level + 1);
                    self.done(m, K::Binary);
                }
            }
        }
    }

    fn type_ref_no_intersection(&mut self) {
        let m = self.mark();
        self.type_ref_contents(false);
        self.done(m, K::TypeReference);
    }

    /// `parsePrefixExpression`.
    fn prefix(&mut self) {
        match self.kind() {
            T::At => {
                // An annotated declaration where an expression may stand is a declaration.
                if self.at_declaration(Ctx::Local) {
                    self.declaration(Ctx::Local);
                    return;
                }
                let m = self.mark();
                let before = self.pos;
                self.annotations();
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
                self.label_definition();
                self.prefix();
                self.done(m, K::Labeled);
            }
            T::Minus | T::Plus | T::MinusMinus | T::PlusPlus | T::Excl | T::ExclExcl => {
                // (The compiler reads a prefix `!!` as two `!`.)
                self.split_excl_excl(self.pos);
                let m = self.mark();
                self.leaf(K::OperationRef);
                self.prefix();
                self.done(m, K::Prefix);
            }
            _ => self.postfix(),
        }
    }

    /// `label@`.
    fn label_definition(&mut self) {
        let lm = self.mark();
        self.bump();
        self.bump();
        self.done(lm, K::LabelQualifier);
    }

    /// `parsePostfixExpression`.
    fn postfix(&mut self) {
        let m = self.mark();
        if self.at(T::ColonColon) {
            // `::name`, a reference with no receiver.
            self.double_colon_suffix(m);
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
                    if self.at(T::RBracket) {
                        self.error_here();
                    }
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
                T::ColonColon => self.double_colon_suffix(m),
                T::Quest if self.nth(1) == T::ColonColon || (self.nth(1) == T::Quest && self.question_marks_before_double_colon()) => {
                    // `Type?::member`: the `?`s belong to the receiver type.
                    while self.at(T::Quest) {
                        self.bump();
                    }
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

    /// Whether the `fun` here has a name (after its type parameters and receiver).
    fn named_fun_ahead(&mut self) -> bool {
        let saved = self.pos;
        self.pos += 1;
        if self.at(T::Lt) {
            self.pos = self.skip_group(self.pos);
        }
        if let Some(dot) = self.receiver_dot() {
            self.pos = dot + 1;
        }
        let named = self.at(T::Ident);
        self.pos = saved;
        named
    }

    fn question_marks_before_double_colon(&self) -> bool {
        let mut i = self.pos;
        while self.kind_at(i) == T::Quest {
            i += 1;
        }
        self.kind_at(i) == T::ColonColon
    }

    /// `::name` or `::class` after the receiver that started at `m` (if any).
    fn double_colon_suffix(&mut self, m: Mark) {
        self.bump(); // ::
        if self.at(T::Class) {
            self.bump();
            self.done(m, K::ClassLiteral);
            return;
        }
        if self.at(T::Ident) {
            self.leaf(K::NameRef);
        } else {
            self.error_here();
        }
        self.done(m, K::CallableRef);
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
            // No newline check: `parseCallWithClosure` takes an annotated or labelled lambda on
            // the next line as well (the caller checks the newline before a call's first suffix).
            T::Ident => self.nth(1) == T::At && self.adjacent(self.pos + 1) && self.nth(2) == T::LBrace,
            T::At => {
                let mut i = self.pos;
                while self.kind_at(i) == T::At {
                    let j = self.skip_annotation(i);
                    if j == i + 1 {
                        return false;
                    }
                    i = j;
                }
                if self.kind_at(i) == T::Ident && self.kind_at(i + 1) == T::At && self.adjacent(i + 1) {
                    i += 2;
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
            self.annotated_lambda(false);
            self.done(m, K::LambdaArgument);
            any = true;
        }
        any
    }

    /// `parseAnnotatedLambda`: annotations, at most one label, then `{ … }`; false (and nothing
    /// read) if no `{` follows. Where a block is preferred (a branch, a loop body) and the braces
    /// have no `->`, they are a `Block` (under the annotations and label), not a lambda.
    fn annotated_lambda(&mut self, prefer_block: bool) -> bool {
        let m = self.mark();
        let errors = self.errors;
        let annotated = self.annotations();
        let lm = self.mark();
        let labeled = self.at(T::Ident) && self.nth(1) == T::At && self.adjacent(self.pos + 1);
        if labeled {
            self.label_definition();
        }
        if !self.at(T::LBrace) {
            self.rollback(m, errors);
            return false;
        }
        self.function_literal(prefer_block);
        if labeled {
            self.done(lm, K::Labeled);
        }
        if annotated {
            self.done(m, K::Annotated);
        }
        true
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
                // `name =`: the name is a reference, in a `ValueArgumentName`.
                let nm = self.mark();
                self.leaf(K::NameRef);
                self.done(nm, K::ValueArgumentName);
                self.bump();
            }
            self.eat(T::Mul);
            self.expr();
            self.done(am, K::ValueArgument);
            if !self.eat(T::Comma) {
                if self.at_expr_first() && self.pos != before {
                    // "Expecting ','": the next argument follows without one.
                    self.error_here();
                    continue;
                }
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

    /// `parseLabelReferenceWithNoWhitespace`: `@label` after `return`, `break`, `continue`,
    /// `this` or `super`, unless a line break comes first. (A space before the `@` is an error in
    /// the compiler, but still a label; and the name must touch the `@`.)
    fn label_ref(&mut self) {
        if self.at(T::At) && !self.nl() {
            if self.nth(1) == T::Ident && self.adjacent(self.pos + 1) {
                let m = self.mark();
                self.bump();
                self.bump();
                self.done(m, K::LabelQualifier);
            } else {
                // "Label must be named".
                self.error_bump();
            }
        }
    }

    /// `parseAtomicExpression`.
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
                    // `super<Type>`: a type reference between the brackets, if they close.
                    let sm = self.mark();
                    let errors = self.errors;
                    let saved = self.enter(false);
                    self.speculative += 1;
                    self.bump();
                    self.type_ref();
                    self.speculative -= 1;
                    self.leave(saved);
                    if !self.eat(T::Gt) {
                        self.rollback(sm, errors);
                    }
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
                self.object(om, false, false);
                self.done(m, K::ObjectLiteral);
            }
            T::Fun | T::Val | T::Var | T::Class | T::Interface | T::TypeAlias => {
                // `parseLocalDeclaration(rollbackIfDefinitelyNotExpression = newline before)`: a
                // declaration where an expression may be (after an infix name, say); after a line
                // break, only an anonymous function.
                if self.nl() && !(self.at(T::Fun) && !self.named_fun_ahead()) {
                    self.error_recover(&[T::Arrow, T::Comma, T::RPar, T::RBracket, T::LongTemplateEnd], true);
                } else {
                    self.declaration(Ctx::Local);
                }
            }
            T::LBrace => self.function_literal(false),
            T::LBracket => {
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
                self.done(m, K::CollectionLiteral);
            }
            T::Return => {
                self.bump();
                self.label_ref();
                if !self.at_eol_or_semi() && self.at_expr_first() {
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
            _ => {
                // "Expecting an element": the token goes into the error unless something waits
                // for it (`EXPRESSION_FOLLOW`).
                self.error_recover(&[T::Arrow, T::Comma, T::RPar, T::RBracket, T::LongTemplateEnd], true);
            }
        }
    }

    /// The compiler's `EXPRESSION_FIRST`: what an expression may start with.
    fn at_expr_first(&self) -> bool {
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
                T::ShortTemplate => {
                    // `$name`: the entry holds a name reference (or `this`), as in PSI.
                    let em = self.mark();
                    self.bump();
                    match self.kind() {
                        T::Ident => self.leaf(K::NameRef),
                        T::This => self.leaf(K::This),
                        _ => self.error_here(),
                    }
                    self.done(em, K::ShortTemplateEntry);
                }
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
                // A stray backslash ("Unexpected token in a string template").
                T::Unknown => self.error_bump(),
                _ => {
                    self.error_here();
                    break;
                }
            }
        }
        self.done(m, K::StringTemplate);
    }

    /// `parseFunctionLiteral`: `{ a, b -> … }`. Whether it has parameters is known only once the
    /// `->` turns up, so try them and take them back if there is none. With `prefer_block`, braces
    /// without parameters are a `Block`.
    fn function_literal(&mut self, prefer_block: bool) {
        let m = self.mark();
        self.bump(); // {
        let saved = self.enter(true);
        let mut params = false;
        if self.at(T::Arrow) {
            let pm = self.mark();
            self.done(pm, K::ValueParameterList);
            self.bump();
            params = true;
        } else if matches!(self.kind(), T::Ident | T::Colon | T::LPar | T::LBracket) {
            // After `{a,` or `{a:` these must be parameters: without an `->` before the `}` they
            // are kept, with an error. Otherwise they are kept only if an `->` follows.
            let prefer_params = matches!(self.nth(1), T::Comma | T::Colon);
            let pm = self.mark();
            let errors = self.errors;
            self.speculative += 1;
            self.lambda_params();
            self.speculative -= 1;
            if self.eat(T::Arrow) {
                params = true;
            } else if prefer_params && self.at(T::RBrace) {
                self.error_here();
                params = true;
            } else {
                self.rollback(pm, errors);
            }
        }
        if !params && prefer_block {
            self.statements(Ctx::Local, T::RBrace);
            self.leave(saved);
            self.expect(T::RBrace);
            self.done(m, K::Block);
            return;
        }
        let bm = self.mark();
        self.statements(Ctx::Local, T::RBrace);
        self.done(bm, K::Block);
        self.leave(saved);
        self.expect(T::RBrace);
        self.done(m, K::FunctionLiteral);
        self.done(m, K::Lambda);
    }

    /// `parseFunctionLiteralParameterList`: names (or destructurings) with optional types. No
    /// modifiers or annotations: the compiler's parser reads none here.
    fn lambda_params(&mut self) {
        let lm = self.mark();
        loop {
            if self.at(T::Arrow) || self.at(T::Eof) {
                break;
            }
            let pm = self.mark();
            if self.at(T::Colon) {
                self.error_here();
            } else if self.at(T::LPar) || self.at(T::LBracket) {
                let dm = self.mark();
                let mode = if self.nth(1) == T::Val { Destructure::ValOnly } else { Destructure::Short };
                self.destructuring_entries(mode);
                self.done(dm, K::DestructuringDeclaration);
            } else if self.at(T::Ident) {
                self.leaf(K::Name);
            } else {
                self.error_recover(&[T::Arrow], false);
            }
            if self.eat(T::Colon) {
                self.type_ref();
            }
            self.done(pm, K::ValueParameter);
            if self.at(T::Arrow) {
                break;
            }
            if !self.eat(T::Comma) {
                self.error_here();
                break;
            }
        }
        self.done(lm, K::ValueParameterList);
    }

    /// `parseControlStructureBody`: the body of an `if`, a loop or a `when` branch.
    fn control_body(&mut self) {
        if !self.annotated_lambda(true) {
            self.block_level_expression();
        }
    }

    /// `parseCondition`: `( expression )`; the `Condition` is the expression alone.
    fn condition(&mut self) {
        let saved = self.enter(false);
        if self.expect(T::LPar) {
            let cm = self.mark();
            self.expr();
            self.done(cm, K::Condition);
            self.expect(T::RPar);
        }
        self.leave(saved);
    }

    /// `parseIf`. The `then` takes a `;` before `else`; an `else` followed by `->` is the next
    /// `when` entry's, not this `if`'s.
    fn if_expr(&mut self) {
        let m = self.mark();
        self.bump(); // if
        self.condition();
        let tm = self.mark();
        if !self.at(T::Else) && !self.at(T::Semi) {
            self.control_body();
        }
        if self.at(T::Semi) && self.nth(1) == T::Else {
            self.bump();
        }
        self.done(tm, K::Then);
        if self.at(T::Else) && self.nth(1) != T::Arrow {
            self.bump();
            let em = self.mark();
            if !self.at(T::Semi) {
                self.control_body();
            }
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
            // `when (val x = f())`: annotations only, then `val`/`var`.
            let mut j = self.pos;
            while self.kind_at(j) == T::At {
                let k = self.skip_annotation(j);
                if k == j + 1 {
                    break;
                }
                j = k;
            }
            if matches!(self.kind_at(j), T::Val | T::Var) {
                let pm = self.mark();
                self.modifiers();
                self.property(pm, Ctx::Local);
            } else {
                self.expr();
            }
            self.leave(saved);
            self.expect(T::RPar);
        }
        let saved = self.enter(true);
        if self.expect(T::LBrace) {
            while !self.at(T::RBrace) && !self.at(T::Eof) {
                let before = self.pos;
                self.when_entry();
                // The `;` after an entry is not part of it.
                self.eat(T::Semi);
                if self.pos == before {
                    self.error_bump();
                }
            }
            self.expect(T::RBrace);
        }
        self.leave(saved);
        self.done(m, K::When);
    }

    fn when_entry(&mut self) {
        let m = self.mark();
        if self.at(T::Else) {
            self.bump();
            self.when_guard();
            if self.expect(T::Arrow) {
                self.when_entry_body();
            } else if self.at(T::LBrace) {
                self.control_body();
            }
        } else {
            loop {
                while self.at(T::Comma) {
                    self.error_bump();
                }
                let saved = self.enter(false);
                let cm = self.mark();
                match self.kind() {
                    T::In | T::NotIn => {
                        self.leaf(K::OperationRef);
                        self.expr();
                        self.done(cm, K::WhenConditionInRange);
                    }
                    T::Is | T::NotIs => {
                        self.bump();
                        self.type_ref();
                        self.done(cm, K::WhenConditionIsPattern);
                    }
                    T::RBrace | T::Else | T::Arrow | T::Dot => {
                        self.error_here();
                        self.done(cm, K::WhenConditionExpr);
                    }
                    _ => {
                        self.expr();
                        self.done(cm, K::WhenConditionExpr);
                    }
                }
                self.leave(saved);
                if !self.eat(T::Comma) {
                    break;
                }
                if self.at(T::Arrow) {
                    break;
                }
            }
            self.when_guard();
            self.expect(T::Arrow);
            self.when_entry_body();
        }
        self.done(m, K::WhenEntry);
    }

    fn when_entry_body(&mut self) {
        if matches!(self.kind(), T::RBrace | T::In | T::NotIn | T::Is | T::NotIs | T::Else) {
            self.error_here();
        } else {
            self.control_body();
        }
    }

    /// A guard: `is Foo if x > 0 ->`.
    fn when_guard(&mut self) {
        if self.at(T::If) {
            let gm = self.mark();
            self.bump();
            self.expr();
            self.done(gm, K::WhenGuard);
        }
    }

    fn try_expr(&mut self) {
        let m = self.mark();
        self.bump(); // try
        self.block();
        loop {
            if self.at_soft(Soft::Catch) {
                let cm = self.mark();
                self.bump();
                if self.at(T::LPar) {
                    let pm = self.mark();
                    self.bump(); // (
                    let saved = self.enter(false);
                    self.value_param(false);
                    self.eat(T::Comma);
                    self.leave(saved);
                    self.expect(T::RPar);
                    self.done(pm, K::ValueParameterList);
                } else {
                    self.error_here();
                }
                if self.at(T::LBrace) {
                    self.block();
                } else {
                    self.error_here();
                }
                self.done(cm, K::Catch);
            } else if self.at_soft(Soft::Finally) {
                let fm = self.mark();
                self.bump();
                self.block();
                self.done(fm, K::Finally);
                break;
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
            if !self.at(T::RPar) {
                let pm = self.mark();
                if !self.at(T::In) {
                    self.modifiers_except(&[T::In, T::RPar, T::Colon]);
                }
                if self.at(T::Val) || self.at(T::Var) {
                    self.bump();
                }
                if self.at(T::LPar) || self.at(T::LBracket) {
                    let dm = self.mark();
                    let mode = if self.nth(1) == T::Val { Destructure::ValOnly } else { Destructure::Short };
                    self.destructuring_entries(mode);
                    self.done(dm, K::DestructuringDeclaration);
                } else {
                    self.name();
                    if self.eat(T::Colon) {
                        self.type_ref();
                    }
                }
                self.done(pm, K::ValueParameter);
                if self.expect(T::In) {
                    let rm = self.mark();
                    self.expr();
                    self.done(rm, K::LoopRange);
                }
            } else {
                self.error_here();
            }
            self.leave(saved);
            self.expect(T::RPar);
        }
        self.loop_body();
        self.done(m, K::For);
    }

    /// `parseLoopBody`: a `Body`, empty before a `;`.
    fn loop_body(&mut self) {
        let bm = self.mark();
        if !self.at(T::Semi) {
            self.control_body();
        }
        self.done(bm, K::Body);
    }

    fn while_loop(&mut self) {
        let m = self.mark();
        self.bump(); // while
        self.condition();
        self.loop_body();
        self.done(m, K::While);
    }

    /// `parseDoWhile`: no `Body` at all when `while` follows `do` directly.
    fn do_while(&mut self) {
        let m = self.mark();
        self.bump(); // do
        if !self.at(T::While) {
            self.loop_body();
        }
        if self.expect(T::While) {
            self.condition();
        }
        self.done(m, K::DoWhile);
    }
}

/// `MultiDeclarationMode`: what a destructuring entry may start with.
#[derive(Clone, Copy, PartialEq)]
enum Destructure {
    /// Modifiers (`val (a, b)`, lambda and `for` parameters).
    Short,
    /// `val` or `var` on each entry: `(val a, var b) = …`.
    Full,
    /// `val` on each entry: `{ (val a, val b) -> }`.
    ValOnly,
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
