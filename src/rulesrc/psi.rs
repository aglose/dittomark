//! The PSI view: greenlight's syntax tree seen as the Kotlin compiler's PSI.
//!
//! **Frozen interface (WP01); no implementation in v0.2.4.** WP05 implements [`PsiView`] over
//! `kotlin::KtFile`, WP06 the member rows of [`super::allow`], WP07 the walker.
//!
//! A rule written against PSI names classes greenlight's tree does not have as nodes
//! (`KtNameReferenceExpression` for every identifier use, `KtValueArgumentList`,
//! `KtConstructorCalleeExpression`, …) and reads text ranges that must equal PSI's byte for
//! byte (node text is the most used member of the corpus: 197 of 309 rules). The view is the one
//! place where that equality is established:
//!
//! - Its **structure** (class, parent, children, range) is this trait, proven against
//!   `tests/rulesrc/members/*.members`, which the real compiler wrote
//!   (`tools/rulesrc/members-dump.sh`).
//! - Every **member** (`KtCallExpression.calleeExpression`, `getStrictParentOfType`) is a row of
//!   [`super::allow::PSI_MEMBERS`] computed from the structure, proven the same way. A row that
//!   does not match the dump is removed, not patched (gate G1).
//!
//! The class and visitor tables come from reflection over the pinned detekt jars
//! (`tools/rulesrc/generated/<version>/kt-hierarchy.json`, `visitor-chain.json`); they differ
//! between detekt 1.23.8 (163 classes) and 2.0.0-alpha (167), so a view is made for one
//! [`super::spec::ApiGen`].

/// A node of the view: an element PSI has. Opaque; only the view that made it reads it. A view
/// may hand out nodes greenlight's tree has no node for (synthetic nodes).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PsiNode(pub u32);

/// A PSI class or interface (`KtCallExpression`, `KtNamedDeclaration`, `PsiElement`): an index
/// into the view's class table. Values carry it at run time; there is no static typing.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PsiClass(pub u16);

/// A `KtVisitor` method (`visitCallExpression`): an index into the view's visitor table.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VisitMethod(pub u16);

/// The class and visitor tables of one detekt generation, generated from its jar.
pub trait PsiClasses {
    /// The class by its simple name, as rule sources write it (`KtClass`).
    fn class_named(&self, simple: &str) -> Option<PsiClass>;
    fn class_name(&self, class: PsiClass) -> &str;
    /// Whether `class` is `ancestor` or extends / implements it (`is`, `as?`,
    /// `getParentOfType<T>()`).
    fn is_a(&self, class: PsiClass, ancestor: PsiClass) -> bool;
    /// The visitor method by name.
    fn visit_named(&self, name: &str) -> Option<VisitMethod>;
    /// The method `element.accept(visitor)` calls for a concrete class
    /// (`KtClass` -> `visitClass`).
    fn accept_of(&self, class: PsiClass) -> VisitMethod;
    /// The method a visitor method's default body delegates to (`visitClass` ->
    /// `visitClassOrObject` -> `visitNamedDeclaration` -> … -> `visitElement`), or `None` at
    /// `visitElement`, whose default body visits the children.
    fn delegate_of(&self, method: VisitMethod) -> Option<VisitMethod>;
}

/// One file as PSI. Offsets are byte offsets into the file's text as the compiler reads it
/// (line ends normalized to `\n`); PSI's own offsets are UTF-16 code units, so a member that
/// returns an offset converts (a row's business, not the view's).
pub trait PsiView {
    fn classes(&self) -> &dyn PsiClasses;
    /// The `KtFile`.
    fn root(&self) -> PsiNode;
    /// The concrete class of a node (never an interface or an abstract class).
    fn class_of(&self, node: PsiNode) -> PsiClass;
    /// `PsiElement.parent`; `None` for the file.
    fn parent(&self, node: PsiNode) -> Option<PsiNode>;
    /// The element children in source order: what `KtElement.acceptChildren` visits. White
    /// space, comments and leaf tokens are not elements of the first release's view
    /// (`docs/V030-PLAN.md` 6.3: whitespace, comment and KDoc navigation are out).
    fn children(&self, node: PsiNode, out: &mut Vec<PsiNode>);
    /// `PsiElement.textRange` as byte offsets: start (inclusive) and end (exclusive).
    fn text_range(&self, node: PsiNode) -> (u32, u32);
    /// `PsiElement.text`.
    fn text(&self, node: PsiNode) -> &str;
    /// The 1-based line and column of a byte offset, as detekt's `Location` reports them.
    fn line_col(&self, offset: u32) -> (u32, u32);
    /// The file's path relative to the project root, and its name (`KtFile.name`: the base name
    /// in detekt 2.x, the absolute path in 1.23.8; `tools/rulesrc/PROBE-FINDINGS.md` section 5).
    fn file_path(&self) -> &str;
}
