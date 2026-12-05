//! Where the compiler's tree puts a comment: which node it is a child of (ktlint's `treeParent`).
//!
//! A comment lies between two tokens. The compiler's parser puts it, in this order of preference,
//! in the innermost declaration that ends at the token before it and takes the plain comments
//! trailing it on its line (`TrailingCommentsBinder`); in the outermost declaration that starts at
//! the token after it and binds it (`PrecedingCommentsBinder`, `PrecedingDocCommentsBinder`:
//! [`crate::rules::psi::psi_start`]); and else in the innermost node that holds both tokens.

use crate::kotlin::{KtFile, K, T};
use crate::rules::psi::{innermost_at, kdoc_owner, trailing_binder_at, trailing_end};

/// The node comment `c` (an index into `f.lexed.comments`) is a direct child of.
pub fn comment_parent(f: &KtFile, c: u32) -> u32 {
    let tree = f.tree;
    let cm = f.lexed.comments[c as usize];
    let next = f.toks().partition_point(|t| t.start < cm.end) as u32;
    if next > 0 {
        let prev = next - 1;
        if let Some(d) = trailing_binder_at(f, prev) {
            let limit = f.tok(next.min(f.toks().len() as u32 - 1)).start;
            if cm.end <= trailing_end(f, f.tok(prev).end, limit) {
                return d;
            }
        }
    }
    if let Some(d) = kdoc_owner(f, c as usize) {
        return d;
    }
    if next == 0 {
        return 0;
    }
    let mut n = innermost_at(f, next - 1);
    while tree.tok_end[n as usize] <= next {
        match tree.parent_of(n) {
            Some(p) => n = p,
            None => break,
        }
    }
    // A lambda's body takes the comments between its `{` (or `->`) and its `}` that no statement
    // holds.
    if tree.k(n) == K::FunctionLiteral {
        if let Some(b) = tree.child(n, K::Block) {
            let (s, e) = (tree.tok_start[b as usize], tree.tok_end[b as usize]);
            let prev_kind = f.tok(next - 1).kind;
            let before = next <= s
                && (prev_kind == T::Arrow || (prev_kind == T::LBrace && tree.child(n, K::ValueParameterList).is_none()));
            let after = e > s && next == tree.tok_end[n as usize] - 1 && next > e - 1;
            if before || after {
                return b;
            }
        }
    }
    n
}

/// The compiler's name for an element type (`IElementType.debugName`) of a node kind.
pub fn debug_name(k: K) -> &'static str {
    match k {
        K::Error => "ERROR_ELEMENT",
        K::File => "kotlin.FILE",
        K::FileAnnotationList => "FILE_ANNOTATION_LIST",
        K::PackageDirective => "PACKAGE_DIRECTIVE",
        K::ImportList => "IMPORT_LIST",
        K::ImportDirective => "IMPORT_DIRECTIVE",
        K::Class => "CLASS",
        K::ObjectDeclaration => "OBJECT_DECLARATION",
        K::Fun => "FUN",
        K::Property => "PROPERTY",
        K::DestructuringDeclaration => "DESTRUCTURING_DECLARATION",
        K::DestructuringEntry => "DESTRUCTURING_DECLARATION_ENTRY",
        K::TypeAlias => "TYPEALIAS",
        K::PrimaryConstructor => "PRIMARY_CONSTRUCTOR",
        K::SecondaryConstructor => "SECONDARY_CONSTRUCTOR",
        K::ConstructorDelegationCall => "CONSTRUCTOR_DELEGATION_CALL",
        K::ClassInitializer => "CLASS_INITIALIZER",
        K::EnumEntry => "ENUM_ENTRY",
        K::PropertyAccessor => "PROPERTY_ACCESSOR",
        K::PropertyDelegate => "PROPERTY_DELEGATE",
        K::ClassBody => "CLASS_BODY",
        K::Name => "IDENTIFIER",
        K::ModifierList => "MODIFIER_LIST",
        K::AnnotationEntry => "ANNOTATION_ENTRY",
        K::Annotation => "ANNOTATION",
        K::ContextReceiverList => "CONTEXT_RECEIVER_LIST",
        K::TypeParameterList => "TYPE_PARAMETER_LIST",
        K::TypeParameter => "TYPE_PARAMETER",
        K::TypeConstraintList => "TYPE_CONSTRAINT_LIST",
        K::TypeConstraint => "TYPE_CONSTRAINT",
        K::ValueParameterList => "VALUE_PARAMETER_LIST",
        K::ValueParameter => "VALUE_PARAMETER",
        K::SuperTypeList => "SUPER_TYPE_LIST",
        K::SuperTypeCallEntry => "SUPER_TYPE_CALL_ENTRY",
        K::SuperTypeEntry => "SUPER_TYPE_ENTRY",
        K::DelegatedSuperTypeEntry => "DELEGATED_SUPER_TYPE_ENTRY",
        K::TypeReference => "TYPE_REFERENCE",
        K::UserType => "USER_TYPE",
        K::NullableType => "NULLABLE_TYPE",
        K::FunctionType => "FUNCTION_TYPE",
        K::FunctionTypeReceiver => "FUNCTION_TYPE_RECEIVER",
        K::DynamicType => "DYNAMIC_TYPE",
        K::IntersectionType => "INTERSECTION_TYPE",
        K::TypeArgumentList => "TYPE_ARGUMENT_LIST",
        K::TypeProjection => "TYPE_PROJECTION",
        K::Block => "BLOCK",
        K::If => "IF",
        K::Condition => "CONDITION",
        K::Then => "THEN",
        K::Else => "ELSE",
        K::When => "WHEN",
        K::WhenEntry => "WHEN_ENTRY",
        K::WhenConditionExpr => "WHEN_CONDITION_WITH_EXPRESSION",
        K::WhenConditionInRange => "WHEN_CONDITION_IN_RANGE",
        K::WhenConditionIsPattern => "WHEN_CONDITION_IS_PATTERN",
        K::WhenGuard => "WHEN_ENTRY_GUARD",
        K::For => "FOR",
        K::While => "WHILE",
        K::DoWhile => "DO_WHILE",
        K::LoopRange => "LOOP_RANGE",
        K::Body => "BODY",
        K::Try => "TRY",
        K::Catch => "CATCH",
        K::Finally => "FINALLY",
        K::Return => "RETURN",
        K::Throw => "THROW",
        K::Break => "BREAK",
        K::Continue => "CONTINUE",
        K::Binary => "BINARY_EXPRESSION",
        K::BinaryWithType => "BINARY_WITH_TYPE",
        K::IsExpr => "IS_EXPRESSION",
        K::Prefix => "PREFIX_EXPRESSION",
        K::Postfix => "POSTFIX_EXPRESSION",
        K::Call => "CALL_EXPRESSION",
        K::DotQualified => "DOT_QUALIFIED_EXPRESSION",
        K::SafeQualified => "SAFE_ACCESS_EXPRESSION",
        K::ArrayAccess => "ARRAY_ACCESS_EXPRESSION",
        K::Indices => "INDICES",
        K::ValueArgumentList => "VALUE_ARGUMENT_LIST",
        K::ValueArgument => "VALUE_ARGUMENT",
        K::ValueArgumentName => "VALUE_ARGUMENT_NAME",
        K::LambdaArgument => "LAMBDA_ARGUMENT",
        K::Lambda => "LAMBDA_EXPRESSION",
        K::Parenthesized => "PARENTHESIZED",
        K::StringTemplate => "STRING_TEMPLATE",
        K::LiteralStringEntry => "LITERAL_STRING_TEMPLATE_ENTRY",
        K::EscapeStringEntry => "ESCAPE_STRING_TEMPLATE_ENTRY",
        K::ShortTemplateEntry => "SHORT_STRING_TEMPLATE_ENTRY",
        K::LongTemplateEntry => "LONG_STRING_TEMPLATE_ENTRY",
        K::IntConst => "INTEGER_CONSTANT",
        K::FloatConst => "FLOAT_CONSTANT",
        K::BoolConst => "BOOLEAN_CONSTANT",
        K::CharConst => "CHARACTER_CONSTANT",
        K::Null => "NULL",
        K::NameRef => "REFERENCE_EXPRESSION",
        K::This => "THIS_EXPRESSION",
        K::Super => "SUPER_EXPRESSION",
        K::ObjectLiteral => "OBJECT_LITERAL",
        K::CallableRef => "CALLABLE_REFERENCE_EXPRESSION",
        K::ClassLiteral => "CLASS_LITERAL_EXPRESSION",
        K::Labeled => "LABELED_EXPRESSION",
        K::Annotated => "ANNOTATED_EXPRESSION",
        K::CollectionLiteral => "COLLECTION_LITERAL_EXPRESSION",
        K::OperationRef => "OPERATION_REFERENCE",
        K::LabelQualifier => "LABEL_QUALIFIER",
        K::FunctionLiteral => "FUNCTION_LITERAL",
        K::Script => "SCRIPT",
        K::ScriptInitializer => "SCRIPT_INITIALIZER",
        K::CompanionBlock => "COMPANION_BLOCK",
        K::ContractEffectList => "CONTRACT_EFFECT_LIST",
        K::ContractEffect => "CONTRACT_EFFECT",
    }
}

/// The node a comment is a child of in the compiler's tree, with the plain comments a
/// declaration's preceding binder takes.
pub fn comment_parent_bound(f: &KtFile, c: u32) -> u32 {
    let tree = f.tree;
    let p = comment_parent(f, c);
    let cm = f.lexed.comments[c as usize];
    let next = f.toks().partition_point(|t| t.start < cm.end) as u32;
    if (next as usize) >= f.toks().len() || tree.len() == 0 || cm.kind == crate::kotlin::token::CommentKind::KDoc {
        return p;
    }
    // A comment trailing a declaration on its line stays with it.
    if next > 0 {
        if let Some(d) = trailing_binder_at(f, next - 1) {
            if cm.end <= trailing_end(f, f.tok(next - 1).end, f.tok(next).start) {
                return d;
            }
        }
    }
    // The outermost declaration starting at the next token that binds the comment.
    let mut n = innermost_at(f, next);
    let mut best = None;
    while tree.tok_start[n as usize] == next {
        if crate::rules::psi::comment_binder(f, n) != crate::rules::psi::Binds::Nothing && crate::rules::psi::psi_start(f, n) <= cm.start {
            best = Some(n);
        }
        match tree.parent_of(n) {
            Some(q) => n = q,
            None => break,
        }
    }
    best.unwrap_or(p)
}
