//! Questions rules keep asking of the tree, named as the Kotlin compiler's PSI names them, so
//! that a rule ported from detekt or lint reads like its original.

use crate::kotlin::{CommentKind, KtFile, Soft, K, T};

/// `KtProperty.isLocal`: declared inside a function body rather than in a file or class.
pub fn is_local(f: &KtFile, prop: u32) -> bool {
    !matches!(f.tree.parent_of(prop).map(|p| f.tree.k(p)), Some(K::File) | Some(K::ClassBody) | None)
}

/// `isTopLevel`: declared directly in the file.
pub fn is_top_level(f: &KtFile, decl: u32) -> bool {
    matches!(f.tree.parent_of(decl).map(|p| f.tree.k(p)), Some(K::File))
}

/// The nearest enclosing node of a kind, starting with the node itself
/// (`getNonStrictParentOfType`).
pub fn non_strict_parent(f: &KtFile, n: u32, kind: K) -> Option<u32> {
    let mut cur = Some(n);
    while let Some(c) = cur {
        if f.tree.k(c) == kind {
            return Some(c);
        }
        cur = f.tree.parent_of(c);
    }
    None
}

/// The nearest enclosing node of a kind, not counting the node itself (`getStrictParentOfType`).
pub fn strict_parent(f: &KtFile, n: u32, kind: K) -> Option<u32> {
    f.tree.parent_of(n).and_then(|p| non_strict_parent(f, p, kind))
}

pub fn is_override(f: &KtFile, decl: u32) -> bool {
    f.has_modifier(decl, Soft::Override)
}

/// The parameters of a function, constructor or lambda: the `ValueParameter`s of its list.
pub fn value_params<'a>(f: &'a KtFile, decl: u32) -> impl Iterator<Item = u32> + 'a {
    let list = f.tree.child(decl, K::ValueParameterList);
    let it = list.map(|l| f.tree.children(l));
    it.into_iter().flatten().filter(move |&c| f.tree.k(c) == K::ValueParameter)
}

/// A function's receiver type: the `TypeReference` that comes before its name.
pub fn receiver_type(f: &KtFile, fun: u32) -> Option<u32> {
    let name = f.name_node(fun);
    for c in f.tree.children(fun) {
        match f.tree.k(c) {
            K::TypeReference => return if name.map_or(true, |n| c < n) { Some(c) } else { None },
            K::Name | K::ValueParameterList => return None,
            _ => {}
        }
    }
    None
}

/// A function's or accessor's declared return type: the `TypeReference` after its parameters.
pub fn return_type(f: &KtFile, fun: u32) -> Option<u32> {
    let params = f.tree.child(fun, K::ValueParameterList)?;
    f.tree.children(fun).find(|&c| c > params && f.tree.k(c) == K::TypeReference)
}

/// A property's or parameter's declared type: the `TypeReference` after its name.
pub fn declared_type(f: &KtFile, decl: u32) -> Option<u32> {
    let name = f.name_node(decl)?;
    f.tree.children(decl).find(|&c| c > name && f.tree.k(c) == K::TypeReference)
}

/// `bodyBlockExpression`: the `{ … }` body of a function, if it has one.
pub fn body_block(f: &KtFile, fun: u32) -> Option<u32> {
    f.tree.children(fun).find(|&c| f.tree.k(c) == K::Block)
}

/// `bodyExpression`: a function's block, or the expression after its `=`.
pub fn body_expression(f: &KtFile, fun: u32) -> Option<u32> {
    if let Some(b) = body_block(f, fun) {
        return Some(b);
    }
    if f.own_token(fun, T::Eq).is_some() {
        return f.tree.last_child(fun).filter(|&c| is_expression(f.tree.k(c)));
    }
    None
}

/// A property's initializer: the expression after its `=`.
pub fn initializer(f: &KtFile, prop: u32) -> Option<u32> {
    let eq = f.own_token(prop, T::Eq)?;
    f.tree.children(prop).find(|&c| f.tree.tok_start[c as usize] > eq && is_expression(f.tree.k(c)))
}

/// Whether a node kind is an expression (a `KtExpression` that can be evaluated), as opposed to
/// a wrapper such as `Then`, `ValueArgument` or a string template entry.
pub fn is_expression(k: K) -> bool {
    matches!(
        k,
        K::Block
            | K::If
            | K::When
            | K::For
            | K::While
            | K::DoWhile
            | K::Try
            | K::Return
            | K::Throw
            | K::Break
            | K::Continue
            | K::Binary
            | K::BinaryWithType
            | K::IsExpr
            | K::Prefix
            | K::Postfix
            | K::Call
            | K::DotQualified
            | K::SafeQualified
            | K::ArrayAccess
            | K::Lambda
            | K::Parenthesized
            | K::StringTemplate
            | K::IntConst
            | K::FloatConst
            | K::BoolConst
            | K::CharConst
            | K::Null
            | K::NameRef
            | K::This
            | K::Super
            | K::ObjectLiteral
            | K::CallableRef
            | K::ClassLiteral
            | K::Labeled
            | K::Annotated
            | K::CollectionLiteral
            | K::Fun
    )
}

/// The number of children the compiler's tree would have for this node: lintel's `Name` nodes
/// are leaves there, so they don't count (`PsiElement.children.size`).
pub fn psi_child_count(f: &KtFile, n: u32) -> usize {
    f.tree.children(n).filter(|&c| f.tree.k(c) != K::Name).count()
}

/// Whether a node is a `KtCallElement`: something that takes value arguments.
pub fn is_call_element(k: K) -> bool {
    matches!(k, K::Call | K::AnnotationEntry | K::SuperTypeCallEntry | K::ConstructorDelegationCall | K::EnumEntry)
}

/// Whether a `Class` node is an interface (rather than a class).
pub fn is_interface(f: &KtFile, class: u32) -> bool {
    f.own_token(class, T::Interface).is_some()
}

pub fn is_enum(f: &KtFile, class: u32) -> bool {
    f.has_modifier(class, Soft::Enum)
}

pub fn is_companion(f: &KtFile, object: u32) -> bool {
    f.has_modifier(object, Soft::Companion)
}

/// The declarations in a class's or object's body.
pub fn members<'a>(f: &'a KtFile, class: u32) -> impl Iterator<Item = u32> + 'a {
    let body = f.tree.child(class, K::ClassBody);
    body.map(|b| f.tree.children(b)).into_iter().flatten()
}

/// The statements of a block.
pub fn statements<'a>(f: &'a KtFile, block: u32) -> impl Iterator<Item = u32> + 'a {
    f.tree.children(block)
}

/// The callee of a call as a simple name: `foo` in `foo(…)` and in `a.foo(…)`'s selector.
pub fn callee_name<'a>(f: &KtFile<'a>, call: u32) -> Option<&'a [u8]> {
    let c = f.tree.first_child(call)?;
    if f.tree.k(c) == K::NameRef {
        Some(f.text(c))
    } else {
        None
    }
}

/// The value arguments of a call, in order (not its trailing lambdas).
pub fn value_args<'a>(f: &'a KtFile, call: u32) -> impl Iterator<Item = u32> + 'a {
    let list = f.tree.child(call, K::ValueArgumentList);
    list.map(|l| f.tree.children(l)).into_iter().flatten().filter(move |&c| f.tree.k(c) == K::ValueArgument)
}

/// The expression of a value argument (after any `name =` and `*`).
pub fn arg_expression(f: &KtFile, arg: u32) -> Option<u32> {
    f.tree.children(arg).find(|&c| f.tree.k(c) != K::ValueArgumentName)
}

pub fn is_named_arg(f: &KtFile, arg: u32) -> bool {
    f.tree.child(arg, K::ValueArgumentName).is_some()
}

/// The receiver and selector of `a.b` or `a?.b`.
pub fn qualified_parts(f: &KtFile, n: u32) -> Option<(u32, u32)> {
    let mut kids = f.tree.children(n);
    let a = kids.next()?;
    let b = kids.next()?;
    Some((a, b))
}

/// Strip parentheses, labels and annotations from around an expression (`KtPsiUtil.deparenthesize`).
pub fn deparenthesize(f: &KtFile, mut n: u32) -> u32 {
    loop {
        match f.tree.k(n) {
            K::Parenthesized | K::Labeled | K::Annotated => match f.tree.last_child(n) {
                Some(c) => n = c,
                None => return n,
            },
            _ => return n,
        }
    }
}

/// Where the compiler's tree says a declaration starts: at the comments bound to it, if any.
///
/// The Kotlin parser makes the doc comment before a declaration part of it, and failing that the
/// plain comments directly above it (no blank line between). detekt and lint report many findings
/// at "the start of the declaration", which is therefore the comment.
pub fn psi_start(f: &KtFile, decl: u32) -> u32 {
    let first = f.span(decl).0;
    let prev_end = {
        let t = f.tree.tok_start[decl as usize];
        if t == 0 {
            0
        } else {
            f.tok(t - 1).end
        }
    };
    let comments = &f.lexed.comments;
    // Comments that lie between the previous token and this declaration.
    let hi = comments.partition_point(|c| c.start < first);
    let lo = comments[..hi].partition_point(|c| c.start < prev_end);
    let between = &comments[lo..hi];
    if between.is_empty() {
        return first;
    }
    // A doc comment binds: the nearest one.
    if let Some(c) = between.iter().rev().find(|c| c.kind == CommentKind::KDoc) {
        return c.start;
    }
    // Otherwise the run of comments directly above, with no blank line in it or after it, and
    // not sharing a line with the code before.
    let mut start = first;
    let mut next = first;
    for c in between.iter().rev() {
        let gap = &f.src[c.end as usize..next as usize];
        if gap.iter().filter(|&&b| b == b'\n').count() > 1 {
            break;
        }
        // A comment trailing the previous token on its line belongs to that token.
        let before = &f.src[prev_end as usize..c.start as usize];
        if lo < hi && std::ptr::eq(c, &between[0]) && prev_end > 0 && !before.contains(&b'\n') {
            break;
        }
        start = c.start;
        next = c.start;
    }
    start
}

/// The number of a node's lines, first to last inclusive.
pub fn line_span(f: &KtFile, n: u32) -> u32 {
    f.end_line(n) - f.start_line(n) + 1
}

/// The text of a string template if it is a plain literal (no `$` templates), without quotes.
pub fn plain_string<'a>(f: &KtFile<'a>, s: u32) -> Option<&'a [u8]> {
    if f.tree.k(s) != K::StringTemplate {
        return None;
    }
    let mut kids = f.tree.children(s);
    match (kids.next(), kids.next()) {
        (None, _) => Some(b""),
        (Some(only), None) if f.tree.k(only) == K::LiteralStringEntry => Some(f.text(only)),
        _ => None,
    }
}
