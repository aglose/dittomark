//! The compiler's tree as ktlint walks it (`ASTNode`): every element, white space, comments and
//! empty elements included, each with its parent, siblings and children.
//!
//! greenlight's tree leaves out the leaves, and differs from the compiler's in the ways
//! `docs/PORTING.md` lists. A rule that follows `treeParent`, `treeNext`, `firstChildNode` and
//! `nextLeaf` step by step (`standard:indent` keeps a stack of contexts that open and close on
//! exact nodes) needs the compiler's shape, so this module builds it, once per file, in one pass
//! over the nodes and tokens:
//!
//! - every token is a leaf of the node that owns it; a `Name` is the `IDENTIFIER` leaf itself;
//! - white space and comments are leaves of the node the compiler's parser leaves them in: the
//!   declaration that binds them ([`psi_start`], `TrailingCommentsBinder`), a lambda's body (which
//!   takes every comment before its first statement and after its last), or else the innermost
//!   node that holds the code on both sides. A doc comment is a `KDoc` element whose leaves are
//!   its lexer's tokens (its sections, tags and links are not built: nothing here reads them);
//! - the elements greenlight's tree does not have are added: the empty package directive and import
//!   list of a file without them, a package's or import's name as nested qualified expressions,
//!   an import's alias, the constructor callee of an annotation and a supertype call, an annotation's
//!   use-site target, a secondary constructor's (possibly empty) delegation call and its
//!   reference, an enum entry's initializer list, the reference inside `this` and `super`, a
//!   label's `LABEL`, and a context receiver;
//! - an element without tokens (the `THEN` of `if (a) else b`, a missing body) sits at the next
//!   token, after the white space and comments before it; only a secondary constructor's empty
//!   delegation call and its reference sit right after the code before them. The empty package
//!   directive and import list sit at the start of the file (after a shebang line and the white
//!   space that follows it), or right after the file annotations or the package;
//! - a script's `SCRIPT` and its `BLOCK` run from the end of the import list to the end of the
//!   file, white space and comments included;
//! - a doc comment's white space is that of the lexer of the compiler ktlint embeds (2.2.21): a
//!   run of blanks holding a line break is one white space, trailing blanks included.
//!
//! Nodes are numbered in document order (pre-order), so the leaf after a node is the next
//! childless node and the leaf before it the previous one. `greenlight dump --psi` prints the tree
//! as `tools/ktlint/run.sh ast` prints ktlint's own.

use crate::kotlin::token::{CommentKind, Soft};
use crate::kotlin::{KtFile, K, T};
use crate::rules::psi::{comment_binder, psi_start, trailing_end, Binds};

/// An element type: a node kind (`K as u8`), or one of the leaf and extra kinds in [`et`].
pub type Et = u8;

/// ktlint's `ElementType` names for the element types the rules read.
#[allow(dead_code)]
pub mod et {
    use super::Et;
    use crate::kotlin::K;

    pub const FILE: Et = K::File as Et;
    pub const PACKAGE_DIRECTIVE: Et = K::PackageDirective as Et;
    pub const IMPORT_LIST: Et = K::ImportList as Et;
    pub const CLASS: Et = K::Class as Et;
    pub const OBJECT_DECLARATION: Et = K::ObjectDeclaration as Et;
    pub const FUN: Et = K::Fun as Et;
    pub const PROPERTY: Et = K::Property as Et;
    pub const DESTRUCTURING_DECLARATION: Et = K::DestructuringDeclaration as Et;
    pub const TYPEALIAS: Et = K::TypeAlias as Et;
    pub const PRIMARY_CONSTRUCTOR: Et = K::PrimaryConstructor as Et;
    pub const SECONDARY_CONSTRUCTOR: Et = K::SecondaryConstructor as Et;
    pub const CONSTRUCTOR_DELEGATION_CALL: Et = K::ConstructorDelegationCall as Et;
    pub const PROPERTY_ACCESSOR: Et = K::PropertyAccessor as Et;
    pub const CLASS_BODY: Et = K::ClassBody as Et;
    pub const MODIFIER_LIST: Et = K::ModifierList as Et;
    pub const ANNOTATION_ENTRY: Et = K::AnnotationEntry as Et;
    pub const ANNOTATION: Et = K::Annotation as Et;
    pub const CONTEXT_RECEIVER_LIST: Et = K::ContextReceiverList as Et;
    pub const TYPE_PARAMETER_LIST: Et = K::TypeParameterList as Et;
    pub const TYPE_CONSTRAINT_LIST: Et = K::TypeConstraintList as Et;
    pub const TYPE_CONSTRAINT: Et = K::TypeConstraint as Et;
    pub const VALUE_PARAMETER_LIST: Et = K::ValueParameterList as Et;
    pub const VALUE_PARAMETER: Et = K::ValueParameter as Et;
    pub const SUPER_TYPE_LIST: Et = K::SuperTypeList as Et;
    pub const SUPER_TYPE_CALL_ENTRY: Et = K::SuperTypeCallEntry as Et;
    pub const DELEGATED_SUPER_TYPE_ENTRY: Et = K::DelegatedSuperTypeEntry as Et;
    pub const TYPE_REFERENCE: Et = K::TypeReference as Et;
    pub const USER_TYPE: Et = K::UserType as Et;
    pub const NULLABLE_TYPE: Et = K::NullableType as Et;
    pub const TYPE_ARGUMENT_LIST: Et = K::TypeArgumentList as Et;
    pub const BLOCK: Et = K::Block as Et;
    pub const IF: Et = K::If as Et;
    pub const CONDITION: Et = K::Condition as Et;
    pub const THEN: Et = K::Then as Et;
    pub const ELSE: Et = K::Else as Et;
    pub const WHEN: Et = K::When as Et;
    pub const WHEN_ENTRY: Et = K::WhenEntry as Et;
    pub const FOR: Et = K::For as Et;
    pub const WHILE: Et = K::While as Et;
    pub const BODY: Et = K::Body as Et;
    pub const TRY: Et = K::Try as Et;
    pub const CATCH: Et = K::Catch as Et;
    pub const FINALLY: Et = K::Finally as Et;
    pub const BINARY_EXPRESSION: Et = K::Binary as Et;
    pub const BINARY_WITH_TYPE: Et = K::BinaryWithType as Et;
    pub const IS_EXPRESSION: Et = K::IsExpr as Et;
    pub const PREFIX_EXPRESSION: Et = K::Prefix as Et;
    pub const POSTFIX_EXPRESSION: Et = K::Postfix as Et;
    pub const CALL_EXPRESSION: Et = K::Call as Et;
    pub const DOT_QUALIFIED_EXPRESSION: Et = K::DotQualified as Et;
    pub const SAFE_ACCESS_EXPRESSION: Et = K::SafeQualified as Et;
    pub const ARRAY_ACCESS_EXPRESSION: Et = K::ArrayAccess as Et;
    pub const VALUE_ARGUMENT_LIST: Et = K::ValueArgumentList as Et;
    pub const VALUE_ARGUMENT: Et = K::ValueArgument as Et;
    pub const PARENTHESIZED: Et = K::Parenthesized as Et;
    pub const STRING_TEMPLATE: Et = K::StringTemplate as Et;
    pub const LITERAL_STRING_TEMPLATE_ENTRY: Et = K::LiteralStringEntry as Et;
    pub const LONG_STRING_TEMPLATE_ENTRY: Et = K::LongTemplateEntry as Et;
    pub const REFERENCE_EXPRESSION: Et = K::NameRef as Et;
    pub const ANNOTATED_EXPRESSION: Et = K::Annotated as Et;
    pub const OPERATION_REFERENCE: Et = K::OperationRef as Et;
    pub const LABEL_QUALIFIER: Et = K::LabelQualifier as Et;
    pub const FUNCTION_LITERAL: Et = K::FunctionLiteral as Et;

    // Elements greenlight's tree does not have.
    pub const CONSTRUCTOR_CALLEE: Et = 150;
    pub const CONSTRUCTOR_DELEGATION_REFERENCE: Et = 151;
    pub const INITIALIZER_LIST: Et = 152;
    pub const ENUM_ENTRY_SUPERCLASS_REFERENCE_EXPRESSION: Et = 153;
    pub const LABEL: Et = 154;
    pub const IMPORT_ALIAS: Et = 155;
    pub const ANNOTATION_TARGET: Et = 156;
    pub const CONTEXT_RECEIVER: Et = 157;
    pub const KDOC: Et = 158;
    pub const STRING_INTERPOLATION_PREFIX: Et = 159;

    // Leaves.
    pub const WHITE_SPACE: Et = 170;
    pub const EOL_COMMENT: Et = 171;
    pub const BLOCK_COMMENT: Et = 172;
    pub const SHEBANG_COMMENT: Et = 173;
    pub const KDOC_START: Et = 174;
    pub const KDOC_END: Et = 175;
    pub const KDOC_LEADING_ASTERISK: Et = 176;
    /// Any other token of a doc comment.
    pub const KDOC_TOKEN: Et = 177;
    pub const IDENTIFIER: Et = 180;
    pub const LBRACE: Et = 181;
    pub const RBRACE: Et = 182;
    pub const LPAR: Et = 183;
    pub const RPAR: Et = 184;
    pub const LBRACKET: Et = 185;
    pub const RBRACKET: Et = 186;
    pub const EQ: Et = 187;
    pub const COLON: Et = 188;
    pub const ARROW: Et = 189;
    pub const DOT: Et = 190;
    pub const ELVIS: Et = 191;
    pub const COMMA: Et = 192;
    pub const WHERE_KEYWORD: Et = 193;
    pub const CONSTRUCTOR_KEYWORD: Et = 194;
    pub const RETURN_KEYWORD: Et = 195;
    pub const OPEN_QUOTE: Et = 196;
    pub const CLOSING_QUOTE: Et = 197;
    pub const REGULAR_STRING_PART: Et = 198;
    pub const SEMICOLON: Et = 199;
    pub const BY_KEYWORD: Et = 200;
    pub const ELSE_KEYWORD: Et = 201;
    pub const LT: Et = 202;
    pub const GT: Et = 203;
    /// Any other token.
    pub const TOKEN: Et = 255;
}

pub const NONE: u32 = u32::MAX;

/// One element: its type, its place in the tree ([`NONE`] where there is no such node) and the
/// byte offsets of its text.
#[derive(Clone, Copy)]
pub struct Node {
    pub parent: u32,
    pub first: u32,
    pub last: u32,
    pub next: u32,
    pub prev: u32,
    pub start: u32,
    pub end: u32,
    pub ty: Et,
}

/// The tree: its nodes by id, in document order.
#[derive(Default)]
pub struct Ast {
    pub n: Vec<Node>,
}

impl Ast {
    #[inline]
    pub fn len(&self) -> u32 {
        self.n.len() as u32
    }

    #[inline]
    pub fn ty(&self, n: u32) -> Et {
        self.n[n as usize].ty
    }

    /// The element type of a node that may be absent (`node?.elementType`).
    #[inline]
    pub fn ty_of(&self, n: Option<u32>) -> Option<Et> {
        n.map(|n| self.n[n as usize].ty)
    }

    #[inline]
    pub fn parent(&self, n: u32) -> Option<u32> {
        opt(self.n[n as usize].parent)
    }

    #[inline]
    pub fn first_child(&self, n: u32) -> Option<u32> {
        opt(self.n[n as usize].first)
    }

    #[inline]
    pub fn last_child(&self, n: u32) -> Option<u32> {
        opt(self.n[n as usize].last)
    }

    #[inline]
    pub fn next(&self, n: u32) -> Option<u32> {
        opt(self.n[n as usize].next)
    }

    #[inline]
    pub fn prev(&self, n: u32) -> Option<u32> {
        opt(self.n[n as usize].prev)
    }

    #[inline]
    pub fn is_leaf(&self, n: u32) -> bool {
        self.n[n as usize].first == NONE
    }

    #[inline]
    pub fn text_len(&self, n: u32) -> u32 {
        self.n[n as usize].end - self.n[n as usize].start
    }

    #[inline]
    pub fn text<'a>(&self, f: &KtFile<'a>, n: u32) -> &'a [u8] {
        &f.src[self.n[n as usize].start as usize..self.n[n as usize].end as usize]
    }

    /// The children of a node, in order.
    pub fn children(&self, n: u32) -> impl Iterator<Item = u32> + '_ {
        let mut c = self.n[n as usize].first;
        std::iter::from_fn(move || {
            if c == NONE {
                return None;
            }
            let r = c;
            c = self.n[c as usize].next;
            Some(r)
        })
    }

    /// `findChildByType`: the first direct child of a type.
    pub fn child(&self, n: u32, ty: Et) -> Option<u32> {
        self.children(n).find(|&c| self.n[c as usize].ty == ty)
    }

    /// `firstChildLeafOrSelf`.
    pub fn first_leaf(&self, mut n: u32) -> u32 {
        while self.n[n as usize].first != NONE {
            n = self.n[n as usize].first;
        }
        n
    }

    /// `lastChildLeafOrSelf`.
    pub fn last_leaf(&self, mut n: u32) -> u32 {
        while self.n[n as usize].last != NONE {
            n = self.n[n as usize].last;
        }
        n
    }

    /// `nextLeaf`: the first leaf inside a node that has children, else the leaf after it; leaves
    /// without text (empty elements) are passed over.
    pub fn next_leaf(&self, n: u32) -> Option<u32> {
        let mut i = n + 1;
        while i < self.len() {
            if self.n[i as usize].first == NONE && self.n[i as usize].end > self.n[i as usize].start {
                return Some(i);
            }
            i += 1;
        }
        None
    }

    /// `prevLeaf`: the leaf before a node, passing over leaves without text.
    pub fn prev_leaf(&self, n: u32) -> Option<u32> {
        let mut i = n;
        while i > 0 {
            i -= 1;
            if self.n[i as usize].first == NONE && self.n[i as usize].end > self.n[i as usize].start {
                return Some(i);
            }
        }
        None
    }

    /// The leaf before a node, empty elements included (the compiler's `TreeUtil.prevLeaf`).
    pub fn prev_leaf_any(&self, n: u32) -> Option<u32> {
        let mut i = n;
        while i > 0 {
            i -= 1;
            if self.n[i as usize].first == NONE {
                return Some(i);
            }
        }
        None
    }

    #[inline]
    pub fn is_white_space(&self, n: u32) -> bool {
        self.n[n as usize].ty == et::WHITE_SPACE
    }

    pub fn is_white_space_with_newline(&self, f: &KtFile, n: u32) -> bool {
        self.n[n as usize].ty == et::WHITE_SPACE && self.text(f, n).contains(&b'\n')
    }

    /// `isPartOfComment`: a comment, or anything inside a doc comment.
    pub fn is_part_of_comment(&self, n: u32) -> bool {
        match self.n[n as usize].ty {
            et::EOL_COMMENT | et::BLOCK_COMMENT | et::SHEBANG_COMMENT | et::KDOC => true,
            _ => {
                let p = self.n[n as usize].parent;
                p != NONE && self.n[p as usize].ty == et::KDOC
            }
        }
    }

    /// `isCode`: neither white space nor part of a comment.
    #[inline]
    pub fn is_code(&self, n: u32) -> bool {
        !self.is_white_space(n) && !self.is_part_of_comment(n)
    }

    /// `prevCodeLeaf`.
    pub fn prev_code_leaf(&self, n: u32) -> Option<u32> {
        let mut l = self.prev_leaf(n);
        while let Some(x) = l {
            if self.is_code(x) {
                return Some(x);
            }
            l = self.prev_leaf(x);
        }
        None
    }

    /// `nextCodeLeaf`.
    pub fn next_code_leaf(&self, n: u32) -> Option<u32> {
        let mut l = self.next_leaf(n);
        while let Some(x) = l {
            if self.is_code(x) {
                return Some(x);
            }
            l = self.next_leaf(x);
        }
        None
    }

    /// `nextCodeSibling`.
    pub fn next_code_sibling(&self, n: u32) -> Option<u32> {
        let mut s = self.next(n);
        while let Some(x) = s {
            if self.is_code(x) {
                return Some(x);
            }
            s = self.next(x);
        }
        None
    }

    /// `prevCodeSibling`.
    pub fn prev_code_sibling(&self, n: u32) -> Option<u32> {
        let mut s = self.prev(n);
        while let Some(x) = s {
            if self.is_code(x) {
                return Some(x);
            }
            s = self.prev(x);
        }
        None
    }

    /// `findParentByType`: the nearest strict ancestor of a type.
    pub fn find_parent(&self, n: u32, ty: Et) -> Option<u32> {
        let mut p = self.parent(n);
        while let Some(x) = p {
            if self.n[x as usize].ty == ty {
                return Some(x);
            }
            p = self.parent(x);
        }
        None
    }

    /// Whether `anc` is a strict ancestor of `n`.
    pub fn is_ancestor(&self, anc: u32, n: u32) -> bool {
        let mut p = self.parent(n);
        while let Some(x) = p {
            if x == anc {
                return true;
            }
            // Ids are in document order: an ancestor comes before its descendants.
            if x < anc {
                return false;
            }
            p = self.parent(x);
        }
        false
    }
}

#[inline]
fn opt(n: u32) -> Option<u32> {
    if n == NONE {
        None
    } else {
        Some(n)
    }
}

/// Build the compiler's tree of a file.
pub fn build(f: &KtFile) -> Ast {
    build_inner(f, false).0
}

/// The tree with, per node, where it comes from (`rulesrc::psi`'s view): the node of
/// greenlight's tree it is, and the token a leaf is.
pub struct Traced {
    pub ast: Ast,
    /// Per node: the node of greenlight's tree it is ([`NONE`] for an added element, a white
    /// space or a comment). A `Name` maps to its `IDENTIFIER` leaf.
    pub k_of: Vec<u32>,
    /// Per node: the token a leaf is ([`NONE`] for elements, white space, comments and doc
    /// comment leaves). The two leaves of a `$$"` (prefix and quote) are both the quote token.
    pub tok_of: Vec<u32>,
}

/// [`build`], recording where each node comes from. The tree is the same.
pub fn build_traced(f: &KtFile) -> Traced {
    let (ast, t) = build_inner(f, true);
    let (k_of, tok_of) = t.unwrap_or_default();
    Traced { ast, k_of, tok_of }
}

#[allow(clippy::type_complexity)]
fn build_inner(f: &KtFile, trace: bool) -> (Ast, Option<(Vec<u32>, Vec<u32>)>) {
    let cap = f.lexed.toks.len() * 2 + f.tree.len() as usize + f.lexed.comments.len() * 2 + 16;
    let a = Ast { n: Vec::with_capacity(cap) };
    let bom = if f.src.starts_with(&[0xEF, 0xBB, 0xBF]) { 3 } else { 0 };
    let tr = trace.then(|| (Vec::with_capacity(cap), Vec::with_capacity(cap)));
    let mut b = Builder { f, a, pos: bom, ci: 0, tr };
    b.file();
    (b.a, b.tr)
}

struct Builder<'a, 'f> {
    f: &'a KtFile<'f>,
    a: Ast,
    /// Everything before this byte offset is in the tree.
    pos: u32,
    /// The next comment not yet in the tree.
    ci: usize,
    /// When tracing: per node, its node of greenlight's tree and its token.
    tr: Option<(Vec<u32>, Vec<u32>)>,
}

impl Builder<'_, '_> {
    /// When tracing: node `id` is node `k` of greenlight's tree.
    #[inline]
    fn trace_k(&mut self, id: u32, k: u32) {
        if let Some((ks, _)) = &mut self.tr {
            ks[id as usize] = k;
        }
    }

    /// When tracing: leaf `id` is token `t`.
    #[inline]
    fn trace_tok(&mut self, id: u32, t: u32) {
        if let Some((_, ts)) = &mut self.tr {
            ts[id as usize] = t;
        }
    }

    /// Start an element at the current offset, as the last child of `parent`.
    fn open(&mut self, ty: Et, parent: u32) -> u32 {
        let id = self.a.n.len() as u32;
        let prev = if parent == NONE { NONE } else { self.a.n[parent as usize].last };
        if let Some((ks, ts)) = &mut self.tr {
            ks.push(NONE);
            ts.push(NONE);
        }
        self.a.n.push(Node { parent, first: NONE, last: NONE, next: NONE, prev, start: self.pos, end: self.pos, ty });
        if parent != NONE {
            if prev == NONE {
                self.a.n[parent as usize].first = id;
            } else {
                self.a.n[prev as usize].next = id;
            }
            self.a.n[parent as usize].last = id;
        }
        id
    }

    /// End an element at the current offset.
    #[inline]
    fn close(&mut self, id: u32) {
        self.a.n[id as usize].end = self.pos;
    }

    /// A leaf from the current offset to `end`.
    fn leaf(&mut self, ty: Et, parent: u32, end: u32) -> u32 {
        let id = self.open(ty, parent);
        self.pos = end;
        self.a.n[id as usize].end = end;
        id
    }

    /// An element without text, at the current offset.
    fn empty(&mut self, ty: Et, parent: u32) -> u32 {
        self.open(ty, parent)
    }

    /// The white space and comments from the current offset to `to`, as children of `parent`.
    fn gap(&mut self, parent: u32, to: u32) {
        while self.pos < to {
            let f = self.f;
            let cs = &f.lexed.comments;
            while self.ci < cs.len() && cs[self.ci].start < self.pos {
                self.ci += 1;
            }
            if self.ci < cs.len() && cs[self.ci].start < to {
                let c = cs[self.ci];
                self.ci += 1;
                if c.start > self.pos {
                    self.leaf(et::WHITE_SPACE, parent, c.start);
                }
                match c.kind {
                    CommentKind::Line => {
                        self.leaf(et::EOL_COMMENT, parent, c.end);
                    }
                    CommentKind::Block => {
                        self.leaf(et::BLOCK_COMMENT, parent, c.end);
                    }
                    CommentKind::Shebang => {
                        self.leaf(et::SHEBANG_COMMENT, parent, c.end);
                    }
                    CommentKind::KDoc => {
                        let id = self.open(et::KDOC, parent);
                        self.kdoc(id, c.end);
                        self.pos = c.end;
                        self.close(id);
                    }
                }
            } else {
                self.leaf(et::WHITE_SPACE, parent, to);
            }
        }
    }

    /// The leaves of a doc comment that starts at the current offset, as far as rules read them:
    /// the start, every run of white space that holds a line break, the asterisks that begin a
    /// line, and the end; what lies between is one leaf per run.
    ///
    /// This is how the KDoc lexer of the compiler ktlint embeds (2.2.21) cuts white space: a run
    /// of spaces, tabs, form feeds and line breaks is `WHITE_SPACE` if it holds a line break
    /// (trailing spaces included) and text otherwise; asterisks right after such a run are
    /// `KDOC_LEADING_ASTERISK`; `*/` ending the comment is `KDOC_END`.
    fn kdoc(&mut self, id: u32, end: u32) {
        let src = self.f.src;
        let is_ws = |b: u8| matches!(b, b' ' | b'\t' | 0x0C | b'\n');
        let mut i = self.pos as usize;
        let end = end as usize;
        if src[i..end].starts_with(b"/**") {
            self.leaf(et::KDOC_START, id, (i + 3) as u32);
            i += 3;
        }
        // The end marker: the asterisks and slash the comment ends in.
        let mut close = end;
        if end >= i + 2 && src[end - 1] == b'/' && src[end - 2] == b'*' {
            close = end - 2;
            while close > i && src[close - 1] == b'*' {
                close -= 1;
            }
        }
        // Tabs right before the end marker, after text on the same line, are part of it (but
        // not right after the asterisks that begin the line, where a tab starts a code block).
        if close > i && src[close - 1] == b'\t' {
            let mut j = close;
            while j > i && src[j - 1] == b'\t' {
                j -= 1;
            }
            if j > i && !is_ws(src[j - 1]) {
                let mut k = j;
                while k > i && src[k - 1] == b'*' {
                    k -= 1;
                }
                let mut w = k;
                let mut nl = false;
                while w > i && is_ws(src[w - 1]) {
                    nl |= src[w - 1] == b'\n';
                    w -= 1;
                }
                let leading_asterisk = k < j && (k == i || nl);
                if !leading_asterisk {
                    close = j;
                }
            }
        }
        let mut line_start = false;
        while i < close {
            let b = src[i];
            if is_ws(b) {
                let mut j = i;
                let mut nl = false;
                while j < close && is_ws(src[j]) {
                    nl |= src[j] == b'\n';
                    j += 1;
                }
                if nl {
                    self.leaf(et::WHITE_SPACE, id, j as u32);
                    i = j;
                    line_start = true;
                    continue;
                }
                // White space within a line is text.
                let mut j2 = j;
                while j2 < close && !(is_ws(src[j2]) && ws_run_has_newline(src, j2, close)) {
                    j2 += 1;
                }
                self.leaf(et::KDOC_TOKEN, id, j2 as u32);
                i = j2;
                line_start = false;
                continue;
            }
            if line_start && b == b'*' {
                let mut j = i;
                while j < close && src[j] == b'*' {
                    j += 1;
                }
                // `*/` in the middle of a comment (a nested one) is text.
                if j < close && src[j] == b'/' {
                    self.leaf(et::KDOC_TOKEN, id, (j + 1) as u32);
                    i = j + 1;
                } else {
                    self.leaf(et::KDOC_LEADING_ASTERISK, id, j as u32);
                    i = j;
                }
                line_start = false;
                continue;
            }
            let mut j = i;
            while j < close && !(is_ws(src[j]) && ws_run_has_newline(src, j, close)) {
                j += 1;
            }
            self.leaf(et::KDOC_TOKEN, id, j as u32);
            i = j;
            line_start = false;
        }
        if close < end {
            self.leaf(et::KDOC_END, id, end as u32);
        }
    }

    /// A token as a leaf of `parent`, after the white space and comments before it.
    fn tok(&mut self, parent: u32, t: u32, ty: Et) -> u32 {
        let tok = self.f.tok(t);
        self.gap(parent, tok.start);
        let id = self.leaf(ty, parent, tok.end);
        self.trace_tok(id, t);
        id
    }

    /// Where the comments end that a node's `TrailingCommentsBinder` gives it.
    fn trailing(&self, n: u32) -> u32 {
        let f = self.f;
        let tree = f.tree;
        let (ts, te) = (tree.tok_start[n as usize], tree.tok_end[n as usize]);
        if te <= ts || self.ci >= f.lexed.comments.len() {
            return self.pos;
        }
        if tree.k(n) == K::ImportDirective || comment_binder(f, n) != Binds::Nothing {
            let end = f.tok(te - 1).end;
            let limit = f.tok(te.min(f.lexed.toks.len() as u32 - 1)).start;
            return trailing_end(f, end, limit.max(end));
        }
        self.pos
    }

    /// Where a node starts: at the comments bound to it, or its first token. An empty one sits at
    /// the next token, after the white space and comments before that (the parser binds an empty
    /// element to the right unless its type is left-bound, which only the constructor delegation
    /// call and its reference are).
    fn lo(&self, n: u32) -> u32 {
        let f = self.f;
        let tree = f.tree;
        if tree.tok_end[n as usize] <= tree.tok_start[n as usize] {
            return f.span(n).0.max(self.pos);
        }
        if self.ci >= f.lexed.comments.len() {
            return f.tok(tree.tok_start[n as usize]).start;
        }
        psi_start(f, n).max(self.pos)
    }

    fn file(&mut self) {
        let f = self.f;
        let tree = f.tree;
        self.pos = 0;
        let root = self.open(et::FILE, NONE);
        if tree.len() > 0 {
            self.trace_k(root, 0);
        }
        let bom = if f.src.starts_with(&[0xEF, 0xBB, 0xBF]) { 3 } else { 0 };
        self.pos = bom;
        self.a.n[root as usize].start = bom;
        if tree.len() == 0 {
            self.empty(et::PACKAGE_DIRECTIVE, root);
            self.empty(et::IMPORT_LIST, root);
            self.gap(root, f.src.len() as u32);
            self.close(root);
            return;
        }
        let mut kids = tree.children(0).peekable();
        let mut annotations = false;
        // The file's own tokens (stray semicolons) start after the children taken so far.
        let mut t = tree.tok_start[0];
        if let Some(&c) = kids.peek() {
            if tree.k(c) == K::FileAnnotationList {
                kids.next();
                self.node(c, root);
                t = t.max(tree.tok_end[c as usize]);
                annotations = true;
            }
        }
        match kids.peek() {
            Some(&c) if tree.k(c) == K::PackageDirective => {
                kids.next();
                self.node(c, root);
                t = t.max(tree.tok_end[c as usize]);
            }
            _ => {
                // `BindFirstShebangWithWhitespaceOnly`: a shebang line and the white space after it
                // come before the empty package directive.
                let cs = &f.lexed.comments;
                if !annotations && self.ci < cs.len() && cs[self.ci].kind == CommentKind::Shebang && cs[self.ci].start == self.pos {
                    let end = cs[self.ci].end;
                    self.gap(root, end);
                    let stop = f.tok(0).start.min(cs.get(self.ci).map_or(u32::MAX, |c| c.start));
                    if stop > self.pos {
                        self.gap(root, stop);
                    }
                }
                self.empty(et::PACKAGE_DIRECTIVE, root);
            }
        }
        match kids.peek() {
            Some(&c) if tree.k(c) == K::ImportList => {
                kids.next();
                self.node(c, root);
                t = t.max(tree.tok_end[c as usize]);
            }
            _ => {
                self.empty(et::IMPORT_LIST, root);
            }
        }
        let first = kids.peek().copied();
        let script = first.filter(|&c| tree.k(c) == K::Script);
        if script.is_some() || f.script {
            // A script and its block run from the import list to the end of the file, white
            // space and comments included.
            let s = self.open(K::Script as Et, root);
            let b = self.open(et::BLOCK, s);
            if let Some(sc) = script {
                self.trace_k(s, sc);
                match tree.child(sc, K::Block) {
                    Some(blk) => {
                        self.trace_k(b, blk);
                        let first = tree.first_child(blk);
                        self.rest(blk, b, first, tree.tok_start[blk as usize]);
                    }
                    None => {
                        let first = tree.first_child(sc);
                        self.rest(sc, b, first, tree.tok_start[sc as usize]);
                    }
                }
            }
            self.gap(b, f.src.len() as u32);
            self.close(b);
            self.close(s);
        } else {
            self.rest(0, root, first, t);
            self.gap(root, f.src.len() as u32);
        }
        self.close(root);
    }

    /// A node of greenlight's tree, as a child of `parent`.
    fn node(&mut self, n: u32, parent: u32) {
        let f = self.f;
        let tree = f.tree;
        let k = tree.k(n);
        let (ts, te) = (tree.tok_start[n as usize], tree.tok_end[n as usize]);
        match k {
            // A name is the identifier leaf itself.
            K::Name => {
                for t in ts..te {
                    let id = self.tok(parent, t, et::IDENTIFIER);
                    self.trace_k(id, n);
                }
                return;
            }
            K::LabelQualifier => {
                if te > ts {
                    self.gap(parent, f.tok(ts).start);
                }
                let id = self.open(k as Et, parent);
                self.trace_k(id, n);
                let label = self.open(et::LABEL, id);
                for t in ts..te {
                    let ty = self.tok_ty(k, t);
                    self.tok(label, t, ty);
                }
                self.close(label);
                self.close(id);
                return;
            }
            K::PackageDirective => {
                let lo = self.lo(n);
                self.gap(parent, lo);
                let id = self.open(k as Et, parent);
                self.trace_k(id, n);
                // Its modifier list, if any (an error the compiler reports later), then the name.
                let mut t = ts;
                for c in tree.children(n) {
                    while t < tree.tok_start[c as usize] {
                        let ty = self.tok_ty(k, t);
                        self.tok(id, t, ty);
                        t += 1;
                    }
                    self.node(c, id);
                    t = t.max(tree.tok_end[c as usize]);
                }
                if t < te && f.tok(t).kind == T::Package {
                    self.tok(id, t, et::TOKEN);
                    t += 1;
                }
                let mut e = te;
                while e > t && !matches!(f.tok(e - 1).kind, T::Ident) {
                    e -= 1;
                }
                self.qualified(id, t, e);
                for t in e..te {
                    let ty = self.tok_ty(k, t);
                    self.tok(id, t, ty);
                }
                self.close(id);
                return;
            }
            K::ImportDirective => {
                let lo = self.lo(n);
                self.gap(parent, lo);
                let id = self.open(k as Et, parent);
                self.trace_k(id, n);
                let mut t = ts;
                if t < te && f.tok(t).kind == T::Ident && f.tok(t).soft() == Soft::Import {
                    self.tok(id, t, et::TOKEN);
                    t += 1;
                }
                // The name runs to `.*`, `as` or the end.
                let alias = tree.child(n, K::Name);
                let mut name_end = alias.map_or(te, |a| tree.tok_start[a as usize]);
                while name_end > t && f.tok(name_end - 1).kind == T::As {
                    name_end -= 1;
                }
                let mut q_end = name_end;
                while q_end > t && matches!(f.tok(q_end - 1).kind, T::Mul | T::Dot | T::Semi) {
                    q_end -= 1;
                }
                // `a.b.*`: the last dot belongs to the star, not to the name.
                let mut e = t;
                while e < q_end {
                    let kind = f.tok(e).kind;
                    if kind == T::Dot && (e + 1 >= q_end || f.tok(e + 1).kind == T::Mul) {
                        break;
                    }
                    e += 1;
                }
                self.qualified(id, t, e);
                t = e;
                while t < name_end {
                    let ty = self.tok_ty(k, t);
                    self.tok(id, t, ty);
                    t += 1;
                }
                if let Some(a) = alias {
                    self.gap(id, f.tok(t.min(tree.tok_start[a as usize])).start);
                    let al = self.open(et::IMPORT_ALIAS, id);
                    while t < tree.tok_start[a as usize] {
                        self.tok(al, t, et::TOKEN);
                        t += 1;
                    }
                    self.node(a, al);
                    self.close(al);
                    t = tree.tok_end[a as usize];
                }
                while t < te {
                    let ty = self.tok_ty(k, t);
                    self.tok(id, t, ty);
                    t += 1;
                }
                let hi = self.trailing(n);
                if hi > self.pos {
                    self.gap(id, hi);
                }
                self.close(id);
                return;
            }
            _ => {}
        }
        // A lambda's body takes every comment before its first statement and after its last one;
        // an empty one without comments sits right before the closing brace.
        let lambda_body = k == K::Block && parent != NONE && self.a.n[parent as usize].ty == et::FUNCTION_LITERAL;
        let mut hi_body = 0;
        let lo = if lambda_body {
            let fl = tree.parent_of(n).unwrap_or(0);
            let rbrace = f.tok(tree.tok_end[fl as usize].saturating_sub(1)).start;
            let cs = &f.lexed.comments;
            let first_code = if te > ts { f.tok(ts).start } else { rbrace };
            let lead = cs[self.ci.min(cs.len())..].iter().find(|c| c.start >= self.pos).filter(|c| c.start < first_code).map(|c| c.start);
            let last_code = if te > ts { f.tok(te - 1).end } else { self.pos };
            let i = cs.partition_point(|c| c.start < rbrace);
            if i > 0 && cs[i - 1].start >= last_code && cs[i - 1].start >= self.pos {
                hi_body = cs[i - 1].end;
            }
            match lead {
                Some(s) => s,
                None if te > ts => self.lo(n),
                None => rbrace.max(self.pos),
            }
        } else {
            self.lo(n)
        };
        self.gap(parent, lo);
        let id = self.open(k as Et, parent);
        self.trace_k(id, n);
        let first = tree.first_child(n);
        self.rest(n, id, first, ts);
        let hi = if lambda_body { hi_body } else { self.trailing(n) };
        if hi > self.pos {
            self.gap(id, hi);
        }
        self.close(id);
    }

    /// The children of node `n` from child `kid` on and its own tokens from `t` on, as children of
    /// the element `id`.
    fn rest(&mut self, n: u32, id: u32, kid: Option<u32>, mut t: u32) {
        let f = self.f;
        let tree = f.tree;
        let k = tree.k(n);
        let te = tree.tok_end[n as usize];
        let end = tree.end[n as usize];
        let mut c = kid.unwrap_or(end);
        loop {
            if c < end && tree.tok_start[c as usize] <= t {
                self.child(n, k, c, id);
                t = t.max(tree.tok_end[c as usize]);
                c = tree.end[c as usize];
                continue;
            }
            if t >= te {
                break;
            }
            self.own(k, t, id);
            t += 1;
        }
    }

    /// Child `c` of node `n` (of kind `k`), under the element `id`.
    fn child(&mut self, n: u32, k: K, c: u32, id: u32) {
        let f = self.f;
        let tree = f.tree;
        let ck = tree.k(c);
        match (k, ck) {
            (K::SuperTypeCallEntry | K::AnnotationEntry, K::TypeReference) => {
                let lo = self.lo(c);
                self.gap(id, lo);
                let callee = self.open(et::CONSTRUCTOR_CALLEE, id);
                self.node(c, callee);
                self.close(callee);
            }
            (K::ContextReceiverList, K::TypeReference) => {
                let lo = self.lo(c);
                self.gap(id, lo);
                let r = self.open(et::CONTEXT_RECEIVER, id);
                self.node(c, r);
                self.close(r);
            }
            (K::EnumEntry, K::ValueArgumentList) => {
                let lo = self.lo(c);
                self.gap(id, lo);
                let list = self.open(et::INITIALIZER_LIST, id);
                let call = self.open(et::SUPER_TYPE_CALL_ENTRY, list);
                let callee = self.open(et::CONSTRUCTOR_CALLEE, call);
                let ty = self.open(et::TYPE_REFERENCE, callee);
                let user = self.open(et::USER_TYPE, ty);
                self.empty(et::ENUM_ENTRY_SUPERCLASS_REFERENCE_EXPRESSION, user);
                self.node(c, call);
                self.close(call);
                self.close(list);
            }
            (K::SecondaryConstructor, K::ValueParameterList) => {
                self.node(c, id);
                // The delegation call is always there in the compiler's tree, empty when the
                // source has none.
                if tree.child(n, K::ConstructorDelegationCall).is_none() {
                    let call = self.empty(et::CONSTRUCTOR_DELEGATION_CALL, id);
                    self.empty(et::CONSTRUCTOR_DELEGATION_REFERENCE, call);
                }
            }
            _ => self.node(c, id),
        }
    }

    /// Own token `t` of a node of kind `k`, under the element `id`.
    fn own(&mut self, k: K, t: u32, id: u32) {
        let f = self.f;
        let kind = f.tok(t).kind;
        match (k, kind) {
            (K::This | K::Super, T::This | T::Super) => {
                self.gap(id, f.tok(t).start);
                let r = self.open(et::REFERENCE_EXPRESSION, id);
                self.tok(r, t, et::TOKEN);
                self.close(r);
            }
            (K::ConstructorDelegationCall, T::This | T::Super) => {
                self.gap(id, f.tok(t).start);
                let r = self.open(et::CONSTRUCTOR_DELEGATION_REFERENCE, id);
                self.tok(r, t, et::TOKEN);
                self.close(r);
            }
            // `$$"…"`: the dollars are an interpolation prefix, an element of its own.
            (K::StringTemplate, T::OpenQuote) if f.src[f.tok(t).start as usize] == b'$' => {
                let tok = f.tok(t);
                self.gap(id, tok.start);
                let mut q = tok.start;
                while q < tok.end && f.src[q as usize] == b'$' {
                    q += 1;
                }
                let r = self.open(et::STRING_INTERPOLATION_PREFIX, id);
                let p = self.leaf(et::TOKEN, r, q);
                self.trace_tok(p, t);
                self.close(r);
                let o = self.leaf(et::OPEN_QUOTE, id, tok.end);
                self.trace_tok(o, t);
            }
            // A use-site target: `@file:`, `@get:`, …
            (K::AnnotationEntry | K::Annotation, T::Ident)
                if t > 0 && f.tok(t - 1).kind == T::At && (t + 1) < f.lexed.toks.len() as u32 && f.tok(t + 1).kind == T::Colon =>
            {
                self.gap(id, f.tok(t).start);
                let r = self.open(et::ANNOTATION_TARGET, id);
                self.tok(r, t, et::TOKEN);
                self.close(r);
            }
            _ => {
                let ty = self.tok_ty(k, t);
                self.tok(id, t, ty);
            }
        }
    }

    /// A package's or import's name, tokens `from..to`: a reference, or qualified expressions
    /// nested to the left (`a.b.c` is `(a.b).c`).
    fn qualified(&mut self, parent: u32, from: u32, to: u32) {
        let f = self.f;
        if from >= to {
            return;
        }
        // The last dot that is followed by a name splits the expression.
        let mut dot = None;
        let mut t = to;
        while t > from + 1 {
            t -= 1;
            if f.tok(t).kind == T::Dot && t + 1 < to {
                dot = Some(t);
                break;
            }
        }
        match dot {
            None => {
                self.gap(parent, f.tok(from).start);
                let r = self.open(et::REFERENCE_EXPRESSION, parent);
                self.tok(r, from, et::IDENTIFIER);
                self.close(r);
                for t in from + 1..to {
                    self.tok(parent, t, et::TOKEN);
                }
            }
            Some(d) => {
                self.gap(parent, f.tok(from).start);
                let q = self.open(et::DOT_QUALIFIED_EXPRESSION, parent);
                self.qualified(q, from, d);
                self.tok(q, d, et::DOT);
                self.gap(q, f.tok(d + 1).start);
                let r = self.open(et::REFERENCE_EXPRESSION, q);
                self.tok(r, d + 1, et::IDENTIFIER);
                self.close(r);
                for t in d + 2..to {
                    self.tok(q, t, et::TOKEN);
                }
                self.close(q);
            }
        }
    }

    /// The element type of a token that is a node of kind `k`'s own.
    fn tok_ty(&self, k: K, t: u32) -> Et {
        let tok = self.f.tok(t);
        match tok.kind {
            T::Ident => match tok.soft() {
                _ if matches!(k, K::NameRef | K::LabelQualifier | K::OperationRef) => et::IDENTIFIER,
                Soft::None => et::IDENTIFIER,
                Soft::Where => et::WHERE_KEYWORD,
                Soft::Constructor if matches!(k, K::PrimaryConstructor | K::SecondaryConstructor) => et::CONSTRUCTOR_KEYWORD,
                Soft::By => et::BY_KEYWORD,
                _ => et::TOKEN,
            },
            T::LBrace => et::LBRACE,
            T::RBrace => et::RBRACE,
            T::LPar => et::LPAR,
            T::RPar => et::RPAR,
            T::LBracket => et::LBRACKET,
            T::RBracket => et::RBRACKET,
            T::Eq => et::EQ,
            T::Colon => et::COLON,
            T::Arrow => et::ARROW,
            T::Dot => et::DOT,
            T::Elvis => et::ELVIS,
            T::Comma => et::COMMA,
            T::Semi => et::SEMICOLON,
            T::Return => et::RETURN_KEYWORD,
            T::Else => et::ELSE_KEYWORD,
            T::OpenQuote => et::OPEN_QUOTE,
            T::CloseQuote => et::CLOSING_QUOTE,
            T::StrPart => et::REGULAR_STRING_PART,
            T::Lt => et::LT,
            T::Gt => et::GT,
            _ => et::TOKEN,
        }
    }
}

/// Whether the run of white space starting at `i` (before `end`) holds a line break.
fn ws_run_has_newline(src: &[u8], mut i: usize, end: usize) -> bool {
    while i < end && matches!(src[i], b' ' | b'\t' | 0x0C | b'\n') {
        if src[i] == b'\n' {
            return true;
        }
        i += 1;
    }
    false
}

/// The compiler's name of an element type, for the ones this module tells apart.
pub fn name(ty: Et) -> &'static str {
    match ty {
        et::CONSTRUCTOR_CALLEE => "CONSTRUCTOR_CALLEE",
        et::CONSTRUCTOR_DELEGATION_REFERENCE => "CONSTRUCTOR_DELEGATION_REFERENCE",
        et::INITIALIZER_LIST => "INITIALIZER_LIST",
        et::ENUM_ENTRY_SUPERCLASS_REFERENCE_EXPRESSION => "ENUM_ENTRY_SUPERCLASS_REFERENCE_EXPRESSION",
        et::LABEL => "LABEL",
        et::IMPORT_ALIAS => "IMPORT_ALIAS",
        et::ANNOTATION_TARGET => "ANNOTATION_TARGET",
        et::CONTEXT_RECEIVER => "CONTEXT_RECEIVER",
        et::KDOC => "KDoc",
        et::STRING_INTERPOLATION_PREFIX => "STRING_INTERPOLATION_PREFIX",
        et::WHITE_SPACE => "WHITE_SPACE",
        et::EOL_COMMENT => "EOL_COMMENT",
        et::BLOCK_COMMENT => "BLOCK_COMMENT",
        et::SHEBANG_COMMENT => "SHEBANG_COMMENT",
        et::KDOC_START => "KDOC_START",
        et::KDOC_END => "KDOC_END",
        et::KDOC_LEADING_ASTERISK => "KDOC_LEADING_ASTERISK",
        et::KDOC_TOKEN => "TOKEN",
        et::IDENTIFIER => "IDENTIFIER",
        et::LBRACE => "LBRACE",
        et::RBRACE => "RBRACE",
        et::LPAR => "LPAR",
        et::RPAR => "RPAR",
        et::LBRACKET => "LBRACKET",
        et::RBRACKET => "RBRACKET",
        et::EQ => "EQ",
        et::COLON => "COLON",
        et::ARROW => "ARROW",
        et::DOT => "DOT",
        et::ELVIS => "ELVIS",
        et::COMMA => "COMMA",
        et::WHERE_KEYWORD => "where",
        et::CONSTRUCTOR_KEYWORD => "constructor",
        et::RETURN_KEYWORD => "return",
        et::OPEN_QUOTE => "OPEN_QUOTE",
        et::CLOSING_QUOTE => "CLOSING_QUOTE",
        et::REGULAR_STRING_PART => "REGULAR_STRING_PART",
        et::SEMICOLON => "SEMICOLON",
        et::BY_KEYWORD => "by",
        et::ELSE_KEYWORD => "else",
        et::LT => "LT",
        et::GT => "GT",
        et::TOKEN => "TOKEN",
        k if (k as usize) <= K::ContractEffect as usize => {
            // SAFETY: `K` is `repr(u8)` with contiguous discriminants up to `ContractEffect`.
            super::comment_util::debug_name(unsafe { std::mem::transmute::<u8, K>(k) })
        }
        _ => "?",
    }
}

/// The tree as `tools/ktlint/run.sh ast` prints ktlint's, without the leaves' text: one element
/// per line, indented by depth, with its type and its offsets in UTF-16 units.
pub fn dump(f: &KtFile) -> String {
    use std::fmt::Write;
    let a = build(f);
    let bom = if f.src.starts_with(&[0xEF, 0xBB, 0xBF]) { 3 } else { 0 };
    let mut units = vec![0u32; f.src.len() + 1];
    let mut u = 0u32;
    for (i, &b) in f.src.iter().enumerate() {
        units[i] = u;
        if i >= bom {
            u += ((b & 0xC0) != 0x80) as u32 + (b >= 0xF0) as u32;
        }
    }
    units[f.src.len()] = u;
    let mut out = String::new();
    let mut depth = vec![0u32; a.len() as usize];
    for n in 0..a.len() {
        let d = match a.parent(n) {
            Some(p) => depth[p as usize] + 1,
            None => 0,
        };
        depth[n as usize] = d;
        for _ in 0..d {
            out.push_str("  ");
        }
        let nl = if a.is_white_space_with_newline(f, n) { "_NL" } else { "" };
        let _ = writeln!(out, "{}{} {} {}", name(a.ty(n)), nl, units[a.n[n as usize].start as usize], units[a.n[n as usize].end as usize]);
    }
    out
}
