//! What each Kotlin file declares, noted while it is parsed (pass one), and the table of all of
//! them (`World`) that pass two resolves names against.
//!
//! A stub keeps a declaration's shape and the source text of its types. Types are resolved when
//! something asks, in the declaring file's own context (its package and imports), because that
//! needs every file's declarations to be known first.

use crate::classpath::{Classpath, Variance};
use crate::kotlin::{KtFile, Soft, K, T};
use crate::rules::android::{imports, package_name};
use crate::rules::psi;
use super::fx::{FxMap, FxSet};

pub mod flag {
    pub const PRIVATE: u32 = 1;
    pub const PROTECTED: u32 = 1 << 1;
    pub const INTERNAL: u32 = 1 << 2;
    pub const ABSTRACT: u32 = 1 << 3;
    pub const OPEN: u32 = 1 << 4;
    pub const INNER: u32 = 1 << 5;
    pub const DATA: u32 = 1 << 6;
    pub const SUSPEND: u32 = 1 << 7;
    pub const OPERATOR: u32 = 1 << 8;
    pub const VAR: u32 = 1 << 9;
    pub const CONST: u32 = 1 << 10;
    pub const OVERRIDE: u32 = 1 << 11;
    pub const FUN_INTERFACE: u32 = 1 << 12;
    pub const EXPECT: u32 = 1 << 13;
    pub const ACTUAL: u32 = 1 << 14;
    /// A Java static member (library declarations only).
    pub const STATIC: u32 = 1 << 15;
    /// A primary constructor's `val`/`var` parameter, as a property.
    pub const CTOR_PROP: u32 = 1 << 16;
    /// The `invoke` of a function type, called on a value (`block(…)`): its parameters have no
    /// names a call can use.
    pub const FN_INVOKE: u32 = 1 << 17;
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeclKind {
    Class,
    Interface,
    Object,
    Companion,
    EnumClass,
    EnumEntry,
    AnnotationClass,
    Fun,
    Prop,
    Ctor,
    TypeAlias,
}

impl DeclKind {
    pub fn is_classifier(self) -> bool {
        !matches!(self, DeclKind::Fun | DeclKind::Prop | DeclKind::Ctor | DeclKind::EnumEntry)
    }
}

/// What is known of a declaration's type without resolving anything.
#[derive(Clone, Debug, PartialEq)]
pub enum Hint {
    /// No declared type, and an initializer or body the stub does not read.
    None,
    /// The declared type, as written.
    Text(Box<str>),
    Unit,
    Str,
    Int,
    Long,
    Float,
    Double,
    Bool,
    Char,
    /// `= Name(…)`: the type of a call of this unqualified name.
    CallOf(Box<str>),
}

#[derive(Clone, Debug)]
pub struct ParamStub {
    pub name: Box<str>,
    pub ty: Box<str>,
    pub has_default: bool,
    pub vararg: bool,
}

#[derive(Clone, Debug)]
pub struct Decl {
    pub kind: DeclKind,
    pub name: Box<str>,
    /// For classes, objects and typealiases: the qualified name. Empty otherwise.
    pub fq: Box<str>,
    /// The class this is a member of (an index into the file's `decls`), or `NONE`.
    pub parent: u32,
    pub flags: u32,
    pub type_params: Vec<Box<str>>,
    /// The declaration-site variance of each type parameter (`out T`).
    pub type_param_variance: Vec<Variance>,
    /// The upper bounds of the type parameters as written, inline and in `where`: (parameter,
    /// bound).
    pub type_param_bounds: Vec<(Box<str>, Box<str>)>,
    pub receiver: Option<Box<str>>,
    pub params: Vec<ParamStub>,
    pub ret: Hint,
    pub supers: Vec<Box<str>>,
    pub children: Vec<u32>,
    /// The declaration's node in its file's tree (the same tree whenever the file is parsed).
    pub node: u32,
}

pub const NONE: u32 = u32::MAX;

#[derive(Clone, Debug)]
pub struct Imp {
    pub path: Box<str>,
    /// The name it brings into the file: the alias, else the last segment.
    pub name: Box<str>,
    pub star: bool,
    pub aliased: bool,
}

#[derive(Clone, Debug, Default)]
pub struct FileStub {
    /// The engine's number for the file.
    pub file: u32,
    pub package: Box<str>,
    pub imports: Vec<Imp>,
    pub decls: Vec<Decl>,
    /// The file's text as the first pass parsed it, kept for the second: reading a file again
    /// costs several times what parsing it does.
    pub src: Vec<u8>,
}

fn text(f: &KtFile, n: u32) -> Box<str> {
    f.text_str(n).into()
}

fn ident(name: &[u8]) -> Box<str> {
    let s = std::str::from_utf8(name).unwrap_or("");
    s.trim_matches('`').into()
}

fn modifiers(f: &KtFile, d: u32) -> u32 {
    let mut fl = 0;
    for (m, bit) in [
        (Soft::Private, flag::PRIVATE),
        (Soft::Protected, flag::PROTECTED),
        (Soft::Internal, flag::INTERNAL),
        (Soft::Abstract, flag::ABSTRACT),
        (Soft::Open, flag::OPEN),
        (Soft::Inner, flag::INNER),
        (Soft::Data, flag::DATA),
        (Soft::Suspend, flag::SUSPEND),
        (Soft::Operator, flag::OPERATOR),
        (Soft::Const, flag::CONST),
        (Soft::Override, flag::OVERRIDE),
        (Soft::Expect, flag::EXPECT),
        (Soft::Actual, flag::ACTUAL),
    ] {
        if f.has_modifier(d, m) {
            fl |= bit;
        }
    }
    fl
}

fn type_params(f: &KtFile, d: u32) -> Vec<Box<str>> {
    let Some(list) = f.tree.child(d, K::TypeParameterList) else { return Vec::new() };
    f.tree.children(list).filter(|&c| f.tree.k(c) == K::TypeParameter).filter_map(|c| f.name(c)).map(ident).collect()
}

/// The type parameters' variances and bounds, as `Decl` keeps them.
fn type_param_info(f: &KtFile, d: u32, decl: &mut Decl) {
    let Some(list) = f.tree.child(d, K::TypeParameterList) else { return };
    for c in f.tree.children(list).filter(|&c| f.tree.k(c) == K::TypeParameter) {
        let Some(name) = f.name(c) else { continue };
        let v = if f.has_modifier(c, Soft::Out) {
            Variance::Out
        } else if f.tree.child(c, K::ModifierList).is_some_and(|m| f.own_token(m, T::In).is_some()) {
            Variance::In
        } else {
            Variance::Inv
        };
        decl.type_param_variance.push(v);
        if let Some(b) = f.tree.child(c, K::TypeReference) {
            decl.type_param_bounds.push((ident(name), text(f, b)));
        }
    }
    if let Some(cl) = f.tree.child(d, K::TypeConstraintList) {
        for tc in f.tree.children(cl).filter(|&c| f.tree.k(c) == K::TypeConstraint) {
            let (Some(n), Some(b)) = (f.tree.child(tc, K::NameRef), f.tree.child(tc, K::TypeReference)) else { continue };
            decl.type_param_bounds.push((ident(f.text(n)), text(f, b)));
        }
    }
}

fn params(f: &KtFile, d: u32) -> Vec<ParamStub> {
    psi::value_params(f, d)
        .map(|p| ParamStub {
            name: f.name(p).map(ident).unwrap_or_default(),
            ty: f.tree.child(p, K::TypeReference).map(|t| text(f, t)).unwrap_or_default(),
            has_default: f.own_token(p, T::Eq).is_some(),
            vararg: f.has_modifier(p, Soft::Vararg),
        })
        .collect()
}

/// The type an expression has on its face: a literal, or a call of a plain name.
pub fn hint_of(f: &KtFile, e: u32) -> Hint {
    let e = psi::deparenthesize(f, e);
    match f.tree.k(e) {
        K::StringTemplate => Hint::Str,
        K::BoolConst => Hint::Bool,
        K::CharConst => Hint::Char,
        K::IntConst => int_hint(f.text(e)),
        K::FloatConst => {
            if matches!(f.text(e).last(), Some(b'f' | b'F')) {
                Hint::Float
            } else {
                Hint::Double
            }
        }
        K::Call => match f.tree.first_child(e) {
            Some(c) if f.tree.k(c) == K::NameRef => Hint::CallOf(ident(f.text(c))),
            _ => Hint::None,
        },
        _ => Hint::None,
    }
}

fn int_hint(t: &[u8]) -> Hint {
    let s: String = t.iter().filter(|&&b| b != b'_').map(|&b| (b as char).to_ascii_lowercase()).collect();
    if s.contains('u') {
        return Hint::None;
    }
    if let Some(body) = s.strip_suffix('l') {
        let _ = body;
        return Hint::Long;
    }
    let v = if let Some(h) = s.strip_prefix("0x") {
        u64::from_str_radix(h, 16).ok()
    } else if let Some(b) = s.strip_prefix("0b") {
        u64::from_str_radix(b, 2).ok()
    } else {
        s.parse::<u64>().ok()
    };
    match v {
        Some(v) if v <= i32::MAX as u64 => Hint::Int,
        Some(_) => Hint::Long,
        None => Hint::None,
    }
}

/// The receiver type (before the name) and the declared type (after it) of a function or property.
pub fn receiver_and_type(f: &KtFile, d: u32) -> (Option<u32>, Option<u32>) {
    let name = f.name_node(d);
    let mut recv = None;
    let mut ty = None;
    for c in f.tree.children(d) {
        if f.tree.k(c) == K::TypeReference {
            match name {
                Some(n) if c < n => recv = Some(c),
                _ => {
                    if ty.is_none() {
                        ty = Some(c)
                    }
                }
            }
        }
    }
    (recv, ty)
}

pub fn extract(f: &KtFile, file: u32) -> FileStub {
    let mut s = FileStub { file, package: ident(package_name(f)), imports: Vec::new(), decls: Vec::new(), src: Vec::new() };
    for i in imports(f) {
        let path = std::str::from_utf8(i.path).unwrap_or("").replace('`', "");
        // `a . b` with spaces or comments inside is not worth reading exactly: such an import
        // resolves nothing, which leaves the names it brings unknown.
        s.imports.push(Imp { path: path.into(), name: ident(i.local_name()), star: i.star, aliased: i.alias.is_some() });
    }
    members(f, 0, NONE, &mut s);
    s
}

fn push(s: &mut FileStub, d: Decl) -> u32 {
    let id = s.decls.len() as u32;
    if d.parent != NONE {
        s.decls[d.parent as usize].children.push(id);
    }
    s.decls.push(d);
    id
}

fn members(f: &KtFile, container: u32, parent: u32, s: &mut FileStub) {
    let outer_fq: String = if parent == NONE { s.package.to_string() } else { s.decls[parent as usize].fq.to_string() };
    let qualify = |name: &str| if outer_fq.is_empty() { name.to_string() } else { format!("{outer_fq}.{name}") };
    let blank = |kind: DeclKind, name: Box<str>| Decl {
        kind,
        name,
        fq: "".into(),
        parent,
        flags: 0,
        type_params: Vec::new(),
        type_param_variance: Vec::new(),
        type_param_bounds: Vec::new(),
        receiver: None,
        params: Vec::new(),
        ret: Hint::None,
        supers: Vec::new(),
        children: Vec::new(),
        node: NONE,
    };
    for c in f.tree.children(container) {
        match f.tree.k(c) {
            K::Class | K::ObjectDeclaration => {
                let is_object = f.tree.k(c) == K::ObjectDeclaration;
                let kind = if is_object {
                    if psi::is_companion(f, c) {
                        DeclKind::Companion
                    } else {
                        DeclKind::Object
                    }
                } else if psi::is_interface(f, c) {
                    DeclKind::Interface
                } else if psi::is_enum(f, c) {
                    DeclKind::EnumClass
                } else if f.has_modifier(c, Soft::Annotation) {
                    DeclKind::AnnotationClass
                } else {
                    DeclKind::Class
                };
                let name = match f.name(c) {
                    Some(n) => ident(n),
                    None if kind == DeclKind::Companion => "Companion".into(),
                    None => continue,
                };
                let mut d = blank(kind, name.clone());
                d.node = c;
                d.fq = qualify(&name).into();
                d.flags = modifiers(f, c);
                // `fun interface`: the parser puts `fun` in the modifier list.
                let fun_kw = f.own_token(c, T::Fun).or_else(|| f.tree.child(c, K::ModifierList).and_then(|m| f.own_token(m, T::Fun)));
                if kind == DeclKind::Interface && fun_kw.is_some() {
                    d.flags |= flag::FUN_INTERFACE;
                }
                d.type_params = type_params(f, c);
                type_param_info(f, c, &mut d);
                if let Some(list) = f.tree.child(c, K::SuperTypeList) {
                    for e in f.tree.children(list) {
                        if let Some(t) = f.tree.child(e, K::TypeReference) {
                            d.supers.push(text(f, t));
                        }
                    }
                }
                let id = push(s, d);
                if let Some(pc) = f.tree.child(c, K::PrimaryConstructor) {
                    let mut ctor = blank(DeclKind::Ctor, "<init>".into());
                    ctor.parent = id;
                    ctor.node = pc;
                    ctor.flags = modifiers(f, pc);
                    ctor.params = params(f, pc);
                    push(s, ctor);
                    for p in psi::value_params(f, pc) {
                        let var = f.own_token(p, T::Var).is_some();
                        if !var && f.own_token(p, T::Val).is_none() {
                            continue;
                        }
                        let Some(pn) = f.name(p) else { continue };
                        let mut prop = blank(DeclKind::Prop, ident(pn));
                        prop.parent = id;
                        prop.node = p;
                        prop.flags = modifiers(f, p) | flag::CTOR_PROP | if var { flag::VAR } else { 0 };
                        prop.ret = f.tree.child(p, K::TypeReference).map(|t| Hint::Text(text(f, t))).unwrap_or(Hint::None);
                        push(s, prop);
                    }
                }
                if let Some(body) = f.tree.child(c, K::ClassBody) {
                    members(f, body, id, s);
                }
            }
            K::EnumEntry => {
                if let Some(n) = f.name(c) {
                    let mut d = blank(DeclKind::EnumEntry, ident(n));
                    d.node = c;
                    push(s, d);
                }
            }
            K::SecondaryConstructor => {
                let mut d = blank(DeclKind::Ctor, "<init>".into());
                d.node = c;
                d.flags = modifiers(f, c);
                d.params = params(f, c);
                push(s, d);
            }
            K::Fun => {
                let Some(n) = f.name(c) else { continue };
                let mut d = blank(DeclKind::Fun, ident(n));
                d.node = c;
                d.flags = modifiers(f, c);
                d.type_params = type_params(f, c);
                type_param_info(f, c, &mut d);
                d.params = params(f, c);
                let (recv, ty) = receiver_and_type(f, c);
                d.receiver = recv.map(|t| text(f, t));
                d.ret = match ty {
                    Some(t) => Hint::Text(text(f, t)),
                    None if psi::body_block(f, c).is_some() => Hint::Unit,
                    None => match psi::body_expression(f, c) {
                        Some(e) => hint_of(f, e),
                        // No body and no type: an abstract or interface function returning Unit.
                        None => Hint::Unit,
                    },
                };
                push(s, d);
            }
            K::Property => {
                let Some(n) = f.name(c) else { continue };
                let mut d = blank(DeclKind::Prop, ident(n));
                d.node = c;
                d.flags = modifiers(f, c) | if f.own_token(c, T::Var).is_some() { flag::VAR } else { 0 };
                d.type_params = type_params(f, c);
                let (recv, ty) = receiver_and_type(f, c);
                d.receiver = recv.map(|t| text(f, t));
                d.ret = match ty {
                    Some(t) => Hint::Text(text(f, t)),
                    None if f.tree.child(c, K::PropertyDelegate).is_some() => Hint::None,
                    None => psi::initializer(f, c).map(|e| hint_of(f, e)).unwrap_or(Hint::None),
                };
                push(s, d);
            }
            K::TypeAlias => {
                let Some(n) = f.name(c) else { continue };
                let name = ident(n);
                let mut d = blank(DeclKind::TypeAlias, name.clone());
                d.node = c;
                d.fq = qualify(&name).into();
                d.flags = modifiers(f, c);
                d.type_params = type_params(f, c);
                d.ret = f.tree.child(c, K::TypeReference).map(|t| Hint::Text(text(f, t))).unwrap_or(Hint::None);
                push(s, d);
            }
            _ => {}
        }
    }
}

/// A declaration: the index of its file in `World::files`, and its index in that file's `decls`.
pub type DeclId = (u32, u32);

/// Every declaration of the project's Kotlin sources, and the libraries.
pub struct World {
    pub files: Vec<FileStub>,
    by_file: FxMap<u32, u32>,
    /// Classes, objects and typealiases by qualified name. A name declared more than once (an
    /// `expect` with its `actual`s, a class per build variant) is in `ambiguous` instead: which
    /// declaration a use means depends on the source set, which is not modelled.
    classifiers: FxMap<Box<str>, DeclId>,
    ambiguous: FxSet<Box<str>>,
    /// Top-level functions and properties, by package, then by name.
    top: FxMap<Box<str>, FxMap<Box<str>, Vec<DeclId>>>,
    /// Every package with a declaration, and every prefix of one.
    packages: FxSet<Box<str>>,
    pub cp: Classpath,
    /// Whether a classpath was given. Without one every library name is unknown.
    pub has_cp: bool,
    /// Every name the default imports' packages declare in the libraries. Most names a file
    /// uses are not among them, and asking each package about each would be most of the work.
    default_names: FxSet<Box<str>>,
    /// Each declaration's signature once a worker has resolved it, for all of them.
    sigs: Vec<Vec<std::sync::OnceLock<std::sync::Arc<super::Sig>>>>,
}

impl World {
    pub fn build(mut files: Vec<FileStub>, cp: Classpath, has_cp: bool) -> World {
        // File order decides nothing below, but keep the table the same from run to run.
        files.sort_by_key(|f| f.file);
        let mut w = World { files, by_file: FxMap::default(), classifiers: FxMap::default(), ambiguous: FxSet::default(), top: FxMap::default(), packages: FxSet::default(), cp, has_cp, default_names: FxSet::default(), sigs: Vec::new() };
        for (fi, f) in w.files.iter().enumerate() {
            w.by_file.insert(f.file, fi as u32);
            if !f.decls.is_empty() {
                let mut p: &str = &f.package;
                while !p.is_empty() && w.packages.insert(p.into()) {
                    p = p.rfind('.').map_or("", |i| &p[..i]);
                }
            }
            for (di, d) in f.decls.iter().enumerate() {
                let id = (fi as u32, di as u32);
                if d.kind.is_classifier() {
                    if w.ambiguous.contains(&d.fq) {
                        continue;
                    }
                    if w.classifiers.insert(d.fq.clone(), id).is_some() {
                        w.classifiers.remove(&d.fq);
                        w.ambiguous.insert(d.fq.clone());
                    }
                } else if d.parent == NONE && matches!(d.kind, DeclKind::Fun | DeclKind::Prop) {
                    w.top.entry(f.package.clone()).or_default().entry(d.name.clone()).or_default().push(id);
                }
            }
        }
        w.sigs = w.files.iter().map(|f| f.decls.iter().map(|_| std::sync::OnceLock::new()).collect()).collect();
        if has_cp {
            for d in crate::rules::android::DEFAULT_IMPORTS {
                w.default_names.extend(w.cp.names_in(d));
            }
        }
        w
    }

    /// Whether a default import's package may declare `name` in the libraries.
    pub fn default_import_may_have(&self, name: &str) -> bool {
        // The classes of function types are in no file.
        self.default_names.contains(name) || name.contains("Function")
    }

    pub fn file_stub(&self, file: u32) -> Option<&FileStub> {
        self.by_file.get(&file).map(|&i| &self.files[i as usize])
    }

    pub fn file_index(&self, file: u32) -> Option<u32> {
        self.by_file.get(&file).copied()
    }

    #[inline]
    pub fn sig_cell(&self, id: DeclId) -> &std::sync::OnceLock<std::sync::Arc<super::Sig>> {
        &self.sigs[id.0 as usize][id.1 as usize]
    }

    #[inline]
    pub fn decl(&self, id: DeclId) -> &Decl {
        &self.files[id.0 as usize].decls[id.1 as usize]
    }

    /// A project class, object or typealias by qualified name, if exactly one is declared.
    pub fn classifier(&self, fq: &str) -> Option<DeclId> {
        self.classifiers.get(fq).copied()
    }

    /// Whether the project declares this name more than once.
    pub fn is_ambiguous(&self, fq: &str) -> bool {
        self.ambiguous.contains(fq)
    }

    pub fn top_level(&self, package: &str, name: &str) -> &[DeclId] {
        self.top.get(package).and_then(|p| p.get(name)).map_or(&[], |v| v.as_slice())
    }

    pub fn has_project_package(&self, package: &str) -> bool {
        self.packages.contains(package)
    }

    pub fn has_package(&self, package: &str) -> bool {
        self.packages.contains(package) || self.cp.has_package(package)
    }
}
