//! detekt `UnnecessaryParentheses` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/UnnecessaryParentheses.kt
//! Default options: {"allowForUnclearPrecedence": false}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnnecessaryParentheses",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    allow_for_unclear_precedence: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { allow_for_unclear_precedence: false };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// `KtDeclaration`: every declaration is an expression to PSI. A file stands for a script's
/// top-level initializer, the parent PSI gives a script's top-level expressions.
fn is_declaration(k: K) -> bool {
    matches!(
        k,
        K::Class
            | K::ObjectDeclaration
            | K::Fun
            | K::Property
            | K::DestructuringDeclaration
            | K::DestructuringEntry
            | K::TypeAlias
            | K::PrimaryConstructor
            | K::SecondaryConstructor
            | K::ClassInitializer
            | K::EnumEntry
            | K::PropertyAccessor
            | K::ValueParameter
            | K::TypeParameter
            | K::FunctionLiteral
            | K::File
    )
}

/// `KtDeclaration` or `KtStatementExpression`: blocks, jumps and loops (and `super`, which the
/// callers have dealt with before they ask).
fn is_declaration_or_statement(k: K) -> bool {
    is_declaration(k) || matches!(k, K::Block | K::Return | K::Throw | K::Break | K::Continue | K::For | K::While | K::DoWhile | K::Finally | K::Super)
}

/// `KtPsiUtil.getOperation`: the sign of a qualified expression, or the operator of a binary,
/// unary, `is` or `as` expression (an infix function's name is `T::Ident`); `T::Eof` for none.
fn operation(f: &KtFile, n: u32) -> T {
    match f.tree.k(n) {
        K::DotQualified => T::Dot,
        K::SafeQualified => T::SafeAccess,
        K::Binary | K::BinaryWithType | K::IsExpr | K::Prefix | K::Postfix => f.op_kind(n),
        _ => T::Eof,
    }
}

/// The ordinal of an operator's `BinaryOperationPrecedence`.
fn precedence(op: T) -> Option<i32> {
    Some(match op {
        T::As | T::AsSafe => 0,
        T::Mul | T::Div | T::Perc => 1,
        T::Plus | T::Minus => 2,
        T::Range | T::RangeUntil => 3,
        T::Ident => 4,
        T::Elvis => 5,
        T::In | T::NotIn | T::Is | T::NotIs => 6,
        T::Lt | T::Gt | T::LtEq | T::GtEq => 7,
        T::EqEq | T::ExclEq | T::EqEqEq | T::ExclEqEq => 8,
        T::AndAnd => 9,
        T::OrOr => 10,
        T::Eq | T::PlusEq | T::MinusEq | T::MulEq | T::DivEq | T::PercEq => 11,
        _ => return None,
    })
}

const MAX_PRIORITY: i32 = 15;

/// `KtPsiUtil.getPriority`.
fn priority(f: &KtFile, n: u32) -> i32 {
    match f.tree.k(n) {
        K::Super => MAX_PRIORITY,
        K::Postfix | K::DotQualified | K::SafeQualified | K::Call | K::ArrayAccess | K::CallableRef | K::ClassLiteral => MAX_PRIORITY - 1,
        K::Prefix | K::Labeled | K::If => MAX_PRIORITY - 2,
        k => match precedence(operation(f, n)) {
            Some(p) => MAX_PRIORITY - 3 - p,
            None if is_declaration_or_statement(k) => 0,
            None => MAX_PRIORITY,
        },
    }
}

/// `KtBinaryExpression.right == child`.
fn is_right_of(f: &KtFile, binary: u32, child: u32) -> bool {
    f.tree.child(binary, K::OperationRef).map_or(false, |op| child > op)
}

fn right_of(f: &KtFile, binary: u32) -> Option<u32> {
    let op = f.tree.child(binary, K::OperationRef)?;
    f.tree.children(binary).find(|&c| c > op)
}

/// `KtPsiUtil.isKeepBinaryExpressionParenthesized`: a line break before the operator of the
/// expression, or of a binary expression that is one of its operands, and so on down.
fn keep_binary_parenthesized(f: &KtFile, mut binary: u32) -> bool {
    let tree = f.tree;
    loop {
        let Some(op) = tree.child(binary, K::OperationRef) else { return false };
        // White space with a line break between the left operand and the operator: the lexer
        // notes exactly that on the operator's token (a line break inside a comment is none).
        if f.first_tok(op).nl_before() {
            return true;
        }
        if let Some(right) = tree.children(binary).find(|&c| c > op) {
            if tree.k(right) == K::Binary && keep_binary_parenthesized(f, right) {
                return true;
            }
        }
        match tree.first_child(binary) {
            Some(left) if left < op && tree.k(left) == K::Binary => binary = left,
            _ => return false,
        }
    }
}

/// Whether an element's text in PSI ends with `)`. A declaration's text takes in the comments
/// that follow it on its line (the parser's `TrailingCommentsBinder`).
fn text_ends_with_rpar(f: &KtFile, e: u32) -> bool {
    let (start, end) = f.span(e);
    if end <= start {
        return false;
    }
    if is_declaration(f.tree.k(e)) && f.tree.k(e) != K::File {
        let comments = &f.lexed.comments;
        let mut last = end;
        for c in &comments[comments.partition_point(|c| c.start < end)..] {
            let gap = &f.src[last as usize..c.start as usize];
            if c.kind == CommentKind::KDoc || !gap.iter().all(|&b| b == b' ' || b == b'\t' || b == 0x0C) {
                break;
            }
            last = c.end;
        }
        if last > end {
            return f.src[last as usize - 1] == b')';
        }
    }
    f.tok(f.tree.tok_end[e as usize] - 1).kind == T::RPar
}

/// `KtPsiUtil.endWithParenthesisOrCallExpression`: the element's text ends with `)` or it is a
/// call, or that holds for its last child, or that one's last child, and so on.
fn ends_with_parenthesis_or_call(f: &KtFile, mut e: u32) -> bool {
    let tree = f.tree;
    loop {
        if tree.k(e) == K::Call || text_ends_with_rpar(f, e) {
            return true;
        }
        // PSI's children: a declaration's name is a leaf there, not a child.
        match tree.children(e).filter(|&c| tree.k(c) != K::Name).last() {
            Some(c) => e = c,
            None => return false,
        }
    }
}

/// `endWithParenthesisOrCallExpression(skipWhitespacesAndCommentsBackward(expression))`: asked
/// of what comes before a parenthesised lambda, which without its parentheses would become the
/// trailing lambda of a call that ends there.
fn previous_sibling_ends_with_parenthesis_or_call(f: &KtFile, cur: u32, parent: u32) -> bool {
    let tree = f.tree;
    let first = tree.tok_start[cur as usize];
    if first == 0 || first <= tree.tok_start[parent as usize] {
        return false;
    }
    // The sibling before is the node that ends right there, or else a token of the parent's.
    let before = first - 1;
    match tree.children(parent).take_while(|&c| c < cur).last() {
        Some(prev) if tree.tok_end[prev as usize] > before => ends_with_parenthesis_or_call(f, prev),
        _ => f.tok(before).kind == T::RPar,
    }
}

/// `KtPsiUtil.areParenthesesNecessary(inner, parenthesized, parent)`, of the Kotlin compiler
/// detekt 2.0.0-alpha.7 ships (2.4.10), branch by branch.
fn are_parentheses_necessary(f: &KtFile, inner: u32, cur: u32, parent: u32) -> bool {
    let tree = f.tree;
    let (ik, pk) = (tree.k(inner), tree.k(parent));
    if pk == K::DelegatedSuperTypeEntry {
        return true;
    }
    if pk == K::Parenthesized || ik == K::Parenthesized {
        return false;
    }
    // A `when`'s subject, and any parenthesised `when`.
    if pk == K::When || ik == K::When {
        return false;
    }
    if pk == K::CollectionLiteral {
        return false;
    }

    if ik == K::If {
        if matches!(pk, K::DotQualified | K::SafeQualified) {
            return true;
        }
        // Up to the enclosing statement: the first ancestor that goes on after the `if` says
        // whether its `else` could capture what follows.
        let end = f.span(cur).1;
        let mut current = Some(parent);
        while let Some(c) = current {
            let k = tree.k(c);
            if is_declaration_or_statement(k) {
                break;
            }
            // A condition's node here takes in the parentheses around it; PSI's is the
            // expression alone, so it ends where that ends.
            let ends = if k == K::Condition { tree.last_child(c).map_or(end, |e| f.span(e).1) } else { f.span(c).1 };
            if ends != end {
                return k != K::Parenthesized && k != K::ValueArgumentList;
            }
            current = tree.parent_of(c);
        }
    }

    if ik == K::Lambda && previous_sibling_ends_with_parenthesis_or_call(f, cur, parent) {
        return true;
    }

    // `(callee)(…)`.
    if pk == K::Call && tree.first_child(parent) == Some(cur) {
        let mut target = inner;
        if ik == K::DotQualified {
            if let Some((_, selector)) = qualified_parts(f, inner) {
                target = selector;
            }
        }
        let tk = tree.k(target);
        if tk == K::NameRef {
            return false;
        }
        // The call is the selector of a qualified expression: `x.(f())()`.
        if let Some(g) = tree.parent_of(parent) {
            if matches!(tree.k(g), K::DotQualified | K::SafeQualified) && qualified_parts(f, g).map_or(false, |(_, selector)| selector == parent) {
                return true;
            }
        }
        if tk == K::Call && tree.child(parent, K::ValueArgumentList).is_none() {
            return true;
        }
        return !matches!(tk, K::This | K::ArrayAccess | K::IntConst | K::FloatConst | K::BoolConst | K::CharConst | K::Null | K::StringTemplate | K::Call);
    }

    if pk == K::ValueArgument && ik == K::Binary && f.op_kind(inner) == T::Lt {
        // `f((a < b), c > d)`: without the parentheses `< b, c >` would be type arguments.
        let list_end = tree.parent_of(parent).map_or(0, |l| tree.end[l as usize]);
        let mut next = tree.end[parent as usize];
        while next < list_end && tree.k(next) != K::ValueArgument {
            next = tree.end[next as usize];
        }
        if next < list_end {
            if let Some(e) = arg_expression(f, next) {
                if tree.k(e) == K::Binary && f.op_kind(e) == T::Gt {
                    return true;
                }
            }
        }
    }

    let inner_op = operation(f, inner);
    if ik == K::Binary {
        if pk == K::Binary && right_of(f, inner).map(|r| tree.k(r)) == Some(K::Return) {
            return true;
        }
        // A binary expression broken before an operator keeps its parentheses, except as an
        // argument, a default value, in a string template, or in the condition, range or index
        // container of its parent (PSI's `KtContainerNode`s that are not a control structure's
        // body).
        if inner_op != T::Elvis
            && !matches!(pk, K::ValueArgument | K::ValueParameter | K::LongTemplateEntry | K::Condition | K::LoopRange | K::Indices)
            && keep_binary_parenthesized(f, inner)
        {
            return true;
        }
    }

    // The parent is no expression: an argument, a branch or body container, a `when` entry or
    // condition, a property delegate, a template entry.
    if !(is_expression(pk) || is_declaration(pk)) {
        return false;
    }
    let parent_op = operation(f, parent);
    // `return (label@ …)`, `return (@Annotation …)`.
    if pk == K::Return && matches!(ik, K::Labeled | K::Annotated) {
        return true;
    }
    // `(x as T) < y`: without the parentheses `T < y` would start type arguments.
    if ik == K::BinaryWithType && parent_op == T::Lt {
        return true;
    }
    if pk == K::Labeled {
        return false;
    }
    if pk == K::Binary && is_right_of(f, parent, cur) {
        // `x ?: (…)` unless a binary expression; `x = (fun() {})`.
        if (parent_op == T::Elvis && ik != K::Binary) || (parent_op == T::Eq && ik == K::Fun) {
            return false;
        }
    }

    let inner_priority = priority(f, inner);
    let parent_priority = priority(f, parent);
    if inner_priority == parent_priority {
        if pk == K::Binary {
            if inner_op == T::AndAnd || inner_op == T::OrOr {
                return false;
            }
            return is_right_of(f, parent, cur);
        }
        // `-(-x)`, `+(++x)`.
        if pk == K::Prefix && ik == K::Prefix {
            if parent_op == T::Plus {
                return inner_op == T::Plus || inner_op == T::PlusPlus;
            }
            if parent_op == T::Minus {
                return inner_op == T::Minus || inner_op == T::MinusMinus;
            }
        }
        return false;
    }
    inner_priority < parent_priority
}

/// detekt's `binaryOp()`: the operator of a binary (not an assignment), `as` or `is` expression.
fn binary_op(f: &KtFile, n: u32) -> Option<T> {
    match f.tree.k(n) {
        K::Binary => Some(f.op_kind(n)).filter(|op| precedence(*op) != Some(11)),
        K::BinaryWithType | K::IsExpr => Some(f.op_kind(n)),
        _ => None,
    }
}

impl Rule {
    /// The three cases `allowForUnclearPrecedence` lets through.
    fn precedence_is_unclear(&self, f: &KtFile, n: u32, inner: u32, parent: u32) -> bool {
        let tree = f.tree;
        let pk = tree.k(parent);
        // A binary operation inside another whose relative precedence people get wrong:
        // `(a && b) || c`, `a ?: (b to c)`, `(a * b) + c`, `(a + b)..c`, `(a ?: b) == c`.
        if let Some(inner_op) = binary_op(f, inner) {
            let mut outer = parent;
            while tree.k(outer) == K::Parenthesized {
                match tree.parent_of(outer) {
                    Some(p) => outer = p,
                    None => break,
                }
            }
            if let (Some(i), Some(o)) = (precedence(inner_op), binary_op(f, outer).and_then(precedence)) {
                let unclear = match i {
                    5 => matches!(o, 8 | 7 | 6),
                    4 => matches!(o, 5 | 4),
                    1 => matches!(o, 2 | 3 | 5),
                    2 => matches!(o, 3 | 5),
                    9 => o == 10,
                    _ => false,
                };
                if unclear {
                    return true;
                }
            }
        }
        // `-(a.b)`, `!(a)`, `++(a)`; but not `++(1.foo)`.
        if pk == K::Prefix {
            let op = f.op_kind(parent);
            let on_constant = tree.k(inner) == K::DotQualified
                && tree.first_child(inner).map_or(false, |r| matches!(tree.k(r), K::IntConst | K::FloatConst | K::BoolConst | K::CharConst | K::Null));
            if matches!(op, T::PlusPlus | T::MinusMinus) && on_constant {
                return false;
            }
            if matches!(op, T::Plus | T::Minus | T::Excl | T::PlusPlus | T::MinusMinus) {
                return true;
            }
        }
        // `1..(.5)`.
        pk == K::Binary && f.op_kind(parent) == T::Range && tree.k(inner) == K::FloatConst && is_right_of(f, parent, n) && f.text(inner).starts_with(b".")
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allow_for_unclear_precedence = cfg.bool("allowForUnclearPrecedence", false);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Parenthesized]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(inner) = tree.first_child(n) else { return };
        let Some(parent) = tree.parent_of(n) else { return };
        if are_parentheses_necessary(f, inner, n, parent) {
            return;
        }
        if self.allow_for_unclear_precedence && self.precedence_is_unclear(f, n, inner, parent) {
            return;
        }
        // Both texts as PSI has them: detekt parses the file with its line ends turned into
        // line feeds.
        let message = format!("Parentheses in {} are unnecessary and can be replaced with: {}", f.text_str(n), f.text_str(deparenthesize(f, n)));
        out.node(f, n, if message.contains('\r') { message.replace("\r\n", "\n").replace('\r', "\n") } else { message });
    }
}
