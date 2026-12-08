//! Kotlin tokens.
//!
//! A token is twelve bytes: where it starts and ends in the file, what it is, and one byte of
//! extra. Whitespace and comments are not tokens: the lexer drops whitespace, notes a newline on
//! the token after it, and writes comments to a side list for the few rules that read them.

/// What a token is. Hard keywords have their own kinds; soft keywords are `Ident`s that carry a
/// [`Soft`] id in the token's `aux` byte, because whether one is a keyword depends on where it is.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum T {
    Eof = 0,
    Unknown,
    Ident,
    IntLit,
    FloatLit,
    CharLit,
    // A string is a run of tokens: the quote, its pieces, the quote.
    OpenQuote,
    CloseQuote,
    StrPart,
    StrEscape,
    ShortTemplate,
    LongTemplateStart,
    LongTemplateEnd,
    // Punctuation.
    LPar,
    RPar,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Comma,
    Semi,
    Colon,
    ColonColon,
    Dot,
    Range,
    RangeUntil,
    SafeAccess,
    Elvis,
    Quest,
    Excl,
    ExclExcl,
    Eq,
    EqEq,
    EqEqEq,
    ExclEq,
    ExclEqEq,
    Lt,
    Gt,
    LtEq,
    GtEq,
    Plus,
    Minus,
    Mul,
    Div,
    Perc,
    PlusPlus,
    MinusMinus,
    PlusEq,
    MinusEq,
    MulEq,
    DivEq,
    PercEq,
    AndAnd,
    OrOr,
    And,
    Arrow,
    DoubleArrow,
    At,
    Hash,
    NotIn,
    NotIs,
    AsSafe,
    // Hard keywords.
    As,
    Break,
    Class,
    Continue,
    Do,
    Else,
    False,
    For,
    Fun,
    If,
    In,
    Interface,
    Is,
    Null,
    Object,
    Package,
    Return,
    Super,
    This,
    Throw,
    True,
    Try,
    TypeAlias,
    Typeof,
    Val,
    Var,
    When,
    While,
    /// `;;`: one token in the compiler's lexer, and not a statement separator.
    DoubleSemi,
}

/// Soft keywords and modifiers: identifiers that mean something in some positions.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Soft {
    None = 0,
    // Modifiers.
    Abstract,
    Actual,
    Annotation,
    Companion,
    Const,
    Crossinline,
    Data,
    Enum,
    Expect,
    External,
    Final,
    Infix,
    Inline,
    Inner,
    Internal,
    Lateinit,
    Noinline,
    Open,
    Operator,
    Out,
    Override,
    Private,
    Protected,
    Public,
    Reified,
    Sealed,
    Suspend,
    Tailrec,
    Value,
    Vararg,
    // Other soft keywords.
    By,
    Catch,
    Constructor,
    Context,
    Delegate,
    Dynamic,
    Field,
    File,
    Finally,
    Get,
    Import,
    Init,
    Param,
    Property,
    Receiver,
    Set,
    Setparam,
    Where,
    All,
    Contract,
}

impl Soft {
    #[inline]
    pub fn is_modifier(self) -> bool {
        (self as u8) >= (Soft::Abstract as u8) && (self as u8) <= (Soft::Vararg as u8)
    }
}

pub const NL_BEFORE: u8 = 0x80;
const SOFT_MASK: u8 = 0x7f;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Tok {
    pub start: u32,
    pub end: u32,
    pub kind: T,
    /// Bit 7: a newline came between the previous token and this one. Bits 0-6: the [`Soft`] id
    /// of an `Ident`, or for an `OpenQuote` 1 when the string is raw.
    pub aux: u8,
}

impl Tok {
    #[inline]
    pub fn nl_before(self) -> bool {
        self.aux & NL_BEFORE != 0
    }
    #[inline]
    pub fn soft(self) -> Soft {
        if self.kind == T::Ident {
            // SAFETY: the lexer only stores valid `Soft` discriminants in the low bits of an Ident.
            unsafe { std::mem::transmute::<u8, Soft>(self.aux & SOFT_MASK) }
        } else {
            Soft::None
        }
    }
    #[inline]
    pub fn is_raw_string(self) -> bool {
        self.kind == T::OpenQuote && self.aux & SOFT_MASK == 1
    }
    #[inline]
    pub fn text<'a>(self, src: &'a [u8]) -> &'a [u8] {
        &src[self.start as usize..self.end as usize]
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CommentKind {
    Line,
    Block,
    KDoc,
    /// `#!…`, the first line of a script (the compiler's `SHEBANG_COMMENT`).
    Shebang,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Comment {
    pub start: u32,
    pub end: u32,
    pub kind: CommentKind,
}

#[inline]
pub fn hard_keyword(s: &[u8]) -> T {
    match s {
        b"as" => T::As,
        b"break" => T::Break,
        b"class" => T::Class,
        b"continue" => T::Continue,
        b"do" => T::Do,
        b"else" => T::Else,
        b"false" => T::False,
        b"for" => T::For,
        b"fun" => T::Fun,
        b"if" => T::If,
        b"in" => T::In,
        b"interface" => T::Interface,
        b"is" => T::Is,
        b"null" => T::Null,
        b"object" => T::Object,
        b"package" => T::Package,
        b"return" => T::Return,
        b"super" => T::Super,
        b"this" => T::This,
        b"throw" => T::Throw,
        b"true" => T::True,
        b"try" => T::Try,
        b"typealias" => T::TypeAlias,
        b"typeof" => T::Typeof,
        b"val" => T::Val,
        b"var" => T::Var,
        b"when" => T::When,
        b"while" => T::While,
        _ => T::Ident,
    }
}

#[inline]
pub fn soft_keyword(s: &[u8]) -> Soft {
    match s {
        b"abstract" => Soft::Abstract,
        b"actual" => Soft::Actual,
        b"annotation" => Soft::Annotation,
        b"companion" => Soft::Companion,
        b"const" => Soft::Const,
        b"crossinline" => Soft::Crossinline,
        b"data" => Soft::Data,
        b"enum" => Soft::Enum,
        b"expect" => Soft::Expect,
        b"external" => Soft::External,
        b"final" => Soft::Final,
        b"infix" => Soft::Infix,
        b"inline" => Soft::Inline,
        b"inner" => Soft::Inner,
        b"internal" => Soft::Internal,
        b"lateinit" => Soft::Lateinit,
        b"noinline" => Soft::Noinline,
        b"open" => Soft::Open,
        b"operator" => Soft::Operator,
        b"out" => Soft::Out,
        b"override" => Soft::Override,
        b"private" => Soft::Private,
        b"protected" => Soft::Protected,
        b"public" => Soft::Public,
        b"reified" => Soft::Reified,
        b"sealed" => Soft::Sealed,
        b"suspend" => Soft::Suspend,
        b"tailrec" => Soft::Tailrec,
        b"value" => Soft::Value,
        b"vararg" => Soft::Vararg,
        b"by" => Soft::By,
        b"catch" => Soft::Catch,
        b"constructor" => Soft::Constructor,
        b"context" => Soft::Context,
        b"delegate" => Soft::Delegate,
        b"dynamic" => Soft::Dynamic,
        b"field" => Soft::Field,
        b"file" => Soft::File,
        b"finally" => Soft::Finally,
        b"get" => Soft::Get,
        b"import" => Soft::Import,
        b"init" => Soft::Init,
        b"param" => Soft::Param,
        b"property" => Soft::Property,
        b"receiver" => Soft::Receiver,
        b"set" => Soft::Set,
        b"setparam" => Soft::Setparam,
        b"where" => Soft::Where,
        b"all" => Soft::All,
        b"contract" => Soft::Contract,
        _ => Soft::None,
    }
}
