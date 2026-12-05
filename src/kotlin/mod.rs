//! Kotlin: lexer, parser and syntax tree.

pub mod kdoc;
pub mod leaves;
pub mod lexer;
pub mod parser;
pub mod syntax;
pub mod token;
mod unicode;

pub use lexer::{lex, Lexed};
pub use syntax::{KtFile, PNode, Tree, K};
pub use token::{Comment, CommentKind, Soft, Tok, T};

/// Everything one thread needs to parse Kotlin files, reused from file to file so that parsing
/// allocates nothing once it has seen its largest file.
#[derive(Default)]
pub struct KtWorkspace {
    pub lexed: Lexed,
    pub pnodes: Vec<PNode>,
    pub tree: Tree,
    pub syntax_errors: u32,
    /// Whether the last file parsed was a script (`parse_script`).
    pub script: bool,
}

impl KtWorkspace {
    pub fn parse(&mut self, src: &[u8]) {
        self.script = false;
        self.parse_inner(src);
    }

    /// Parse a Kotlin script (`.kts`) as the compiler does: the file's child after its package
    /// and imports is a `Script` holding a `Block` of the statements, the expression statements
    /// each in a `ScriptInitializer`.
    pub fn parse_script(&mut self, src: &[u8]) {
        self.script = true;
        self.parse_inner(src);
    }

    fn parse_inner(&mut self, src: &[u8]) {
        lex(src, &mut self.lexed);
        self.syntax_errors = if self.script {
            parser::parse_script(&mut self.lexed.toks, &mut self.pnodes)
        } else {
            parser::parse_mut(&mut self.lexed.toks, &mut self.pnodes)
        };
        self.tree.build(&self.pnodes);
    }
}
