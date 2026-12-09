//! lint's `JavaPerformanceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/JavaPerformanceDetector.java`.
//! Issues:
//! - DrawAllocation: Memory allocations within drawing code (kotlin-syntactic)
//! - UseSparseArrays: HashMap can be replaced with SparseArray (kotlin-syntactic)
//! - UseValueOf: Should use valueOf instead of new (kotlin-syntactic)
//!
//! Java sources are not read; this is the Kotlin side.
//!
//! ## Constructor calls
//!
//! lint looks at calls UAST resolves to a constructor. Kotlin does not say `new`: `Foo()` is a
//! constructor or a function, and only resolving tells (Compose's `Color(…)` and `Path()` are
//! functions named like classes). greenlight takes a call for a constructor where that is certain from
//! the source: a class imported by name from `android.*`, `java.*` or `javax.*` (Java packages
//! have no functions), the same written fully qualified, `SparseArray` where it refers to
//! `android.util.SparseArray`, and the built-in classes `IntArray` (and the other primitive
//! arrays), `Array`, `Any`, and `java.lang`'s `Integer` and `Character` (default imports no
//! `kotlin.*` name shadows). Any other constructor (a class of the project, of a Kotlin library,
//! `ArrayList`, `Pair`, …) is not reported (gap; `refers_to` ignores Kotlin's default imports).
//!
//! - **UseValueOf**: a constructor of `java.lang.Integer`, `Boolean`, `Float`, `Character`,
//!   `Long`, `Double` or `Byte` with one argument. In Kotlin that is `Integer(…)`,
//!   `Character(…)`, an explicit import (`import java.lang.Long as JLong`) or a qualified name.
//! - **UseSparseArrays**: `SparseArray<…>()` with one explicit type argument that is `int`
//!   (Kotlin's non-null `Int`), `Integer`, `boolean` or `Boolean`. An inferred type argument does
//!   not count (lint reads the call's own). A type alias is not followed (gap).
//!
//! ## DrawAllocation
//!
//! lint's visitor keeps one field per file, `mFlagAllocations`, set at *every* `UMethod` it
//! visits to whether that method is `onDraw(Canvas)`, `onMeasure(int, int)`,
//! `onLayout(boolean, int, int, int, int)` or `layout(int, int, int, int)` (by name and JVM
//! parameter types, an extension receiver counting as the first parameter), and never reset when
//! the method ends. Then:
//!
//! - a constructor call is reported when the flag is set, the nearest enclosing `UMethod` is such
//!   a method, the call is not thrown, and it is not "lazily initialized" (below);
//! - a call with an explicit receiver to `getClipBounds()` / `clipBounds()` without arguments is
//!   reported when the flag is set, whatever the enclosing method;
//! - `Bitmap.createBitmap` / `createScaledBitmap` and `BitmapFactory.decode…` likewise, unless
//!   lazily initialized.
//!
//! Because the flag outlives its method, what matters is the order in which UAST visits a file's
//! methods, which is not source order. greenlight replays it, as measured with lint 9.6:
//!
//! - the file facade (top-level functions and properties) comes first, then the classes in source
//!   order;
//! - in a class: first its fields (property initializers and delegates, constructor `val`/`var`
//!   parameters' defaults, enum entries with their bodies, and in a class (not an interface) its
//!   companion's properties), then its methods (functions and property accessors in source order,
//!   then constructors, whose bodies hold the `init` blocks and the plain parameters' defaults),
//!   then its nested classes in source order;
//! - every class except interfaces and annotation classes has a constructor, so an object
//!   literal or a local class always clears the flag once visited;
//! - a local function, a lambda and an anonymous function are not methods: their bodies are
//!   visited in place;
//! - a property has accessor methods unless it is `const`, `@JvmField`, or private with neither
//!   a delegate nor an accessor of its own;
//! - an `internal` member's JVM name is mangled, a `@JvmName` renames it, `suspend` adds a
//!   parameter.
//!
//! Where greenlight cannot tell what lint's flag holds (a type alias in a parameter, an `internal`
//! member, `@JvmName`, companion properties next to object literals, …) it does not report.
//!
//! The quirks reproduced: a `canvas.getClipBounds()` in a property of a class that comes after a
//! top-level `onDraw` is reported; after an object literal in `onDraw`, nothing more in it is;
//! inside an object literal's property in `onDraw` it still is.
//!
//! "Lazily initialized": the nearest `if` above the call (up to the method) has, in its `then`
//! branch, an assignment (`=`, `+=`, …) to a name that its condition mentions (as a name, an
//! operand, `this.x`, or `::x.isInitialized`). Only the nearest `if` counts, the call may be in
//! its `else`, and the right operand of `?:` is behind a synthetic `if` of UAST's own (so never
//! lazy). An assignment to `a.b` counts only if `b` resolves to a Java field: where that decides,
//! greenlight does not report.
//!
//! `getClipBounds()` without a receiver and `x.clipBounds` (a Java getter seen as a property) are
//! reported by lint when they resolve to a member of the enclosing class / to a Java getter; that
//! takes resolving, so greenlight reports neither (gap).

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static DRAW_ALLOCATION: RuleMeta = RuleMeta {
    id: "DrawAllocation",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static USE_SPARSE_ARRAYS: RuleMeta = RuleMeta {
    id: "UseSparseArrays",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static USE_VALUE_OF: RuleMeta = RuleMeta {
    id: "UseValueOf",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&DRAW_ALLOCATION, &USE_SPARSE_ARRAYS, &USE_VALUE_OF];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const ALLOC_MSG: &str = "Avoid object allocations during draw/layout operations (preallocate and reuse instead)";
const CLIP_MSG: &str = "Avoid object allocations during draw operations: Use `Canvas.getClipBounds(Rect)` instead of `Canvas.getClipBounds()` which allocates a temporary `Rect`";

/// Names of the methods that set lint's flag (with the right parameters).
const BLOCKED: [&[u8]; 4] = [b"onDraw", b"onMeasure", b"onLayout", b"layout"];

/// `android.graphics.BitmapFactory`'s methods whose names start with `decode`.
const DECODE: [&[u8]; 6] = [b"decodeByteArray", b"decodeFile", b"decodeFileDescriptor", b"decodeResource", b"decodeResourceStream", b"decodeStream"];

/// What greenlight knows of a yes/no of lint's.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Flag {
    No,
    Yes,
    Unknown,
}

/// How calls met while visiting are judged.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Normal,
    /// The enclosing method is uncertain: no constructor findings.
    NoAlloc,
    /// The flag is uncertain: no findings.
    Unknown,
}

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    /// UseValueOf and UseSparseArrays: per constructor call.
    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let Some(class) = constructed(f, n) else { return };
        match class {
            Ctor::Java(fq) => {
                let simple = fq.rsplit(|&b| b == b'.').next().unwrap_or(fq);
                if fq.starts_with(b"java.lang.")
                    && matches!(simple, b"Integer" | b"Boolean" | b"Float" | b"Character" | b"Long" | b"Double" | b"Byte")
                    && &fq[b"java.lang.".len()..] == simple
                {
                    if f.tree.child(n, K::LambdaArgument).is_some() {
                        return;
                    }
                    let mut args = value_args(f, n);
                    let (Some(arg), None) = (args.next(), args.next()) else { return };
                    let Some(e) = arg_expression(f, arg) else { return };
                    let text = f.text_str(e);
                    let text = if text.contains('\n') { "..." } else { text };
                    let simple = std::str::from_utf8(simple).unwrap_or("");
                    out.report(&USE_VALUE_OF, n, location(f, n), format!("Use `{simple}.valueOf({text})` instead"));
                } else if fq == b"android.util.SparseArray" {
                    let Some(list) = f.tree.child(n, K::TypeArgumentList) else { return };
                    let mut projections = f.tree.children(list).filter(|&c| f.tree.k(c) == K::TypeProjection);
                    let (Some(p), None) = (projections.next(), projections.next()) else { return };
                    let Some(ty) = f.tree.child(p, K::TypeReference) else { return };
                    let msg = match canonical(f, ty) {
                        Some(Prim::Int) | Some(Prim::Integer) => "Use `new SparseIntArray(...)` instead for better performance",
                        Some(Prim::Boolean) | Some(Prim::BooleanBox) => "Use `new SparseBooleanArray(...)` instead for better performance",
                        _ => return,
                    };
                    out.report(&USE_SPARSE_ARRAYS, n, location(f, n), msg);
                }
            }
            Ctor::Builtin => {}
        }
    }

    fn wants_kt_file(&self) -> bool {
        true
    }

    /// DrawAllocation: replay lint's visit of the file.
    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        // Without a method of a blocked name the flag is never set.
        let any = f.tree.descendants(0).any(|n| f.tree.k(n) == K::Fun && f.name_node(n).is_some_and(|m| BLOCKED.contains(&f.text(m))));
        if !any {
            return;
        }
        let mut v = Visit { f, out, state: Flag::No };
        v.file();
    }
}

struct Visit<'s, 'f, 'a> {
    f: &'f KtFile<'a>,
    out: &'s mut Sink,
    /// lint's `mFlagAllocations`.
    state: Flag,
}

impl Visit<'_, '_, '_> {
    fn file(&mut self) {
        let f = self.f;
        let top: Vec<u32> = f.tree.children(0).collect();
        // The facade: top-level properties' initializers, then functions and accessors.
        if top.iter().any(|&d| matches!(f.tree.k(d), K::Fun | K::Property)) {
            for &d in &top {
                if f.tree.k(d) == K::Property {
                    self.property_fields(d, Mode::Normal);
                }
            }
            for &d in &top {
                match f.tree.k(d) {
                    K::Fun => self.method(d),
                    K::Property => self.accessors(d),
                    _ => {}
                }
            }
        }
        for &d in &top {
            if matches!(f.tree.k(d), K::Class | K::ObjectDeclaration) {
                self.class(d, Flag::No);
            }
        }
    }

    /// A class, object, object literal's object or enum entry. `outer_start`: for a companion of
    /// an interface, whether the interface's fields began with the flag possibly set.
    fn class(&mut self, c: u32, outer_start: Flag) {
        let f = self.f;
        let interface = f.tree.k(c) == K::Class && is_interface(f, c);
        let annotation = f.has_modifier(c, Soft::Annotation);
        let has_ctor = !(interface || annotation);
        let members: Vec<u32> = members(f, c).collect();
        let companion = members.iter().copied().find(|&m| f.tree.k(m) == K::ObjectDeclaration && is_companion(f, m));
        let companion_props: Vec<u32> = companion.map(|o| members_of(f, o, K::Property)).unwrap_or_default();

        // Supertype call arguments and delegates: where lint visits them is not known.
        if let Some(list) = f.tree.child(c, K::SuperTypeList) {
            let saved = self.state;
            let constructs = has_construct(f, list);
            self.walk(list, Mode::Unknown);
            self.state = if constructs { Flag::Unknown } else { saved };
        }

        // Fields.
        let start = self.state;
        let ctor_params: Vec<u32> = f.tree.child(c, K::PrimaryConstructor).map(|p| value_params(f, p).collect()).unwrap_or_default();
        let field_params: Vec<u32> = ctor_params.iter().copied().filter(|&p| f.own_token(p, T::Val).is_some() || f.own_token(p, T::Var).is_some()).collect();
        let mut doubt = false;
        if !interface && !companion_props.is_empty() {
            // The companion's properties are among the class's fields, at a place not measured:
            // that matters only if something in the fields changes the flag.
            doubt = field_params.iter().chain(members.iter()).chain(companion_props.iter()).any(|&m| {
                matches!(f.tree.k(m), K::Property | K::ValueParameter | K::EnumEntry) && has_construct(f, m)
            });
        }
        // A companion of an interface: lint may visit its properties with the interface's fields
        // as well, where the flag may have been set.
        let mode = if doubt || outer_start != Flag::No { Mode::Unknown } else { Mode::Normal };
        for &p in &field_params {
            for ch in f.tree.children(p) {
                if !matches!(f.tree.k(ch), K::ModifierList | K::TypeReference | K::Name) {
                    self.walk(ch, if mode == Mode::Unknown { Mode::Unknown } else { Mode::NoAlloc });
                }
            }
        }
        for &m in &members {
            match f.tree.k(m) {
                K::EnumEntry => {
                    if let Some(args) = f.tree.child(m, K::ValueArgumentList) {
                        self.walk(args, mode);
                    }
                    if f.tree.child(m, K::ClassBody).is_some() {
                        if mode == Mode::Unknown {
                            self.walk(m, Mode::Unknown);
                        } else {
                            self.class(m, Flag::No);
                        }
                    }
                }
                K::Property => self.property_fields(m, mode),
                _ => {}
            }
        }
        if !interface {
            for &p in &companion_props {
                self.property_fields(p, mode);
            }
        } else if !companion_props.is_empty() && companion_props.iter().any(|&p| has_construct(f, p)) {
            // Whether lint visits an interface companion's properties here too is not known.
            self.state = Flag::Unknown;
        }
        if doubt {
            self.state = Flag::Unknown;
        }

        // Methods: functions and accessors in source order, then constructors.
        for &m in &members {
            match f.tree.k(m) {
                K::Fun => self.method(m),
                K::Property => self.accessors(m),
                _ => {}
            }
        }
        if has_ctor {
            let name = f.name_node(c).map(|n| f.text(n)).unwrap_or(b"");
            let ctor = if BLOCKED.contains(&name) { Flag::Unknown } else { Flag::No };
            self.state = ctor;
            for &p in &ctor_params {
                if !field_params.contains(&p) {
                    for ch in f.tree.children(p) {
                        if !matches!(f.tree.k(ch), K::ModifierList | K::TypeReference | K::Name) {
                            self.walk(ch, Mode::Normal);
                        }
                    }
                }
            }
            for &m in &members {
                match f.tree.k(m) {
                    K::ClassInitializer => self.walk(m, Mode::Normal),
                    K::SecondaryConstructor => {
                        self.state = ctor;
                        self.walk(m, Mode::Normal);
                    }
                    _ => {}
                }
            }
        }

        // Nested classes.
        for &m in &members {
            if matches!(f.tree.k(m), K::Class | K::ObjectDeclaration) {
                let outer = if interface && Some(m) == companion { start } else { Flag::No };
                self.class(m, outer);
            }
        }
    }

    /// A property's initializer or delegate, as a field.
    fn property_fields(&mut self, p: u32, mode: Mode) {
        let f = self.f;
        for ch in f.tree.children(p) {
            if !matches!(f.tree.k(ch), K::ModifierList | K::TypeReference | K::Name | K::PropertyAccessor | K::TypeParameterList | K::TypeConstraintList) {
                self.walk(ch, mode);
            }
        }
    }

    /// A property's accessor methods, if it has any.
    fn accessors(&mut self, p: u32) {
        let f = self.f;
        let Some(effect) = accessor_effect(f, p) else { return };
        for a in f.tree.children(p) {
            if f.tree.k(a) == K::PropertyAccessor {
                self.state = Flag::No;
                self.walk(a, Mode::Normal);
            }
        }
        self.state = effect;
    }

    /// A function that is a `UMethod`.
    fn method(&mut self, fun: u32) {
        let f = self.f;
        self.state = blocked(f, fun);
        for ch in f.tree.children(fun) {
            if !matches!(f.tree.k(ch), K::ModifierList | K::TypeReference | K::Name | K::TypeParameterList | K::TypeConstraintList) {
                self.walk(ch, Mode::Normal);
            }
        }
        // Overloads of a `@JvmOverloads` function may follow as methods of their own.
        if f.has_annotation(fun, &[b"JvmOverloads"]) {
            self.state = Flag::Unknown;
        }
    }

    /// Visit an expression subtree in source order (UAST's order inside a method body).
    fn walk(&mut self, n: u32, mode: Mode) {
        let f = self.f;
        let end = f.tree.end[n as usize];
        let mut i = n;
        while i < end {
            match f.tree.k(i) {
                K::ModifierList | K::TypeReference | K::TypeArgumentList => {
                    i = f.tree.end[i as usize];
                    continue;
                }
                K::ObjectLiteral => {
                    if let Some(o) = f.tree.child(i, K::ObjectDeclaration) {
                        self.class_in(o, mode);
                    }
                    i = f.tree.end[i as usize];
                    continue;
                }
                K::Class | K::ObjectDeclaration if i != n => {
                    self.class_in(i, mode);
                    i = f.tree.end[i as usize];
                    continue;
                }
                K::Call => self.call(i, mode),
                _ => {}
            }
            i += 1;
        }
    }

    /// A class met inside an expression: visited in place.
    fn class_in(&mut self, c: u32, mode: Mode) {
        if mode == Mode::Unknown {
            // Its methods may still be blocked ones: visit it, but keep the uncertainty.
            self.class(c, Flag::No);
            self.state = Flag::Unknown;
        } else {
            self.class(c, Flag::No);
        }
    }

    fn call(&mut self, n: u32, mode: Mode) {
        if mode == Mode::Unknown || self.state != Flag::Yes {
            return;
        }
        let f = self.f;
        if constructed(f, n).is_some() {
            if mode == Mode::NoAlloc || thrown(f, n) {
                return;
            }
            if enclosing_method(f, n) == Flag::Yes && lazily_initialized(f, n) == Flag::No {
                self.out.report(&DRAW_ALLOCATION, n, location(f, n), ALLOC_MSG);
            }
            return;
        }
        // A method call with an explicit receiver.
        let Some(q) = f.tree.parent_of(n) else { return };
        if !matches!(f.tree.k(q), K::DotQualified | K::SafeQualified) {
            return;
        }
        let Some((receiver, selector)) = qualified_parts(f, q) else { return };
        if selector != n {
            return;
        }
        let Some(name) = callee_name(f, n) else { return };
        match name {
            b"getClipBounds" | b"clipBounds" => {
                if value_args(f, n).next().is_none() && f.tree.child(n, K::LambdaArgument).is_none() {
                    self.out.report(&DRAW_ALLOCATION, n, location(f, n), CLIP_MSG);
                }
            }
            b"createBitmap" | b"createScaledBitmap" | b"decodeByteArray" | b"decodeFile" | b"decodeFileDescriptor" | b"decodeResource"
            | b"decodeResourceStream" | b"decodeStream" => {
                // Static members of `Bitmap` / `BitmapFactory`, reached through the class.
                let class = if DECODE.contains(&name) { "android.graphics.BitmapFactory" } else { "android.graphics.Bitmap" };
                let simple = &class.as_bytes()[b"android.graphics.".len()..];
                let is_class = match f.tree.k(receiver) {
                    K::NameRef => f.text(receiver) == simple && refers_to(f, simple, class) || imported(f, f.text(receiver)) == Some(class.as_bytes()),
                    K::DotQualified => f.text(receiver) == class.as_bytes(),
                    _ => false,
                };
                if is_class && lazily_initialized(f, n) == Flag::No {
                    self.out.report(&DRAW_ALLOCATION, n, location(f, n), ALLOC_MSG);
                }
            }
            _ => {}
        }
    }
}

/// The properties (or other members of a kind) of a class or object body.
fn members_of(f: &KtFile, c: u32, kind: K) -> Vec<u32> {
    members(f, c).filter(|&m| f.tree.k(m) == kind).collect()
}

/// Whether a subtree holds a class (an object literal, a local class or object, an enum entry
/// with a body): something with methods of its own.
fn has_construct(f: &KtFile, n: u32) -> bool {
    f.tree.descendants(n).any(|i| matches!(f.tree.k(i), K::ObjectLiteral | K::Class | K::ObjectDeclaration) || (f.tree.k(i) == K::EnumEntry && f.tree.child(i, K::ClassBody).is_some()))
}

/// What a property's accessors do to the flag: `None` if it has no accessor methods, else
/// `No` (an accessor is never a blocked method) or `Unknown`.
fn accessor_effect(f: &KtFile, p: u32) -> Option<Flag> {
    if f.has_modifier(p, Soft::Const) || f.has_annotation(p, &[b"JvmField"]) {
        return None;
    }
    if f.tree.child(p, K::PropertyDelegate).is_some() || receiver_type(f, p).is_some() {
        return Some(Flag::No);
    }
    let mut accessor = false;
    for a in f.tree.children(p) {
        if f.tree.k(a) == K::PropertyAccessor {
            accessor = true;
            if f.tree.children(a).any(|c| !matches!(f.tree.k(c), K::ModifierList | K::ValueParameterList | K::TypeReference)) {
                return Some(Flag::No);
            }
        }
    }
    if f.has_modifier(p, Soft::Private) {
        return if accessor { Some(Flag::Unknown) } else { None };
    }
    Some(Flag::No)
}

/// Whether a function that is a `UMethod` sets lint's flag.
fn blocked(f: &KtFile, fun: u32) -> Flag {
    let Some(name) = f.name_node(fun).map(|n| f.text(n)) else { return Flag::No };
    let expected: &[Prim] = match name {
        b"onDraw" => &[Prim::Canvas],
        b"onMeasure" => &[Prim::Int, Prim::Int],
        b"onLayout" => &[Prim::Boolean, Prim::Int, Prim::Int, Prim::Int, Prim::Int],
        b"layout" => &[Prim::Int, Prim::Int, Prim::Int, Prim::Int],
        _ => return Flag::No,
    };
    // An internal member's JVM name is mangled; `@JvmName` renames.
    let member = f.tree.parent_of(fun).is_some_and(|p| f.tree.k(p) == K::ClassBody);
    if (member && f.has_modifier(fun, Soft::Internal)) || f.has_annotation(fun, &[b"JvmName"]) || f.tree.child(fun, K::ContextReceiverList).is_some() {
        return Flag::Unknown;
    }
    // `suspend` adds a `Continuation` parameter.
    if f.has_modifier(fun, Soft::Suspend) {
        return Flag::No;
    }
    let receiver = receiver_type(f, fun);
    let params: Vec<u32> = value_params(f, fun).collect();
    if params.len() + receiver.is_some() as usize != expected.len() {
        return Flag::No;
    }
    let mut result = Flag::Yes;
    let types = receiver.into_iter().map(|r| (r, false)).chain(params.iter().map(|&p| (p, true)));
    for ((ty, is_param), want) in types.zip(expected.iter()) {
        let got = if is_param {
            if f.has_modifier(ty, Soft::Vararg) {
                Some(Prim::Other)
            } else {
                match f.tree.child(ty, K::TypeReference) {
                    Some(t) => canonical(f, t),
                    None => return Flag::Unknown,
                }
            }
        } else {
            canonical(f, ty)
        };
        match got {
            Some(g) if g == *want => {}
            Some(_) => return Flag::No,
            None => result = Flag::Unknown,
        }
    }
    result
}

/// The JVM types lint compares against, by their canonical text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Prim {
    /// `int`
    Int,
    /// `java.lang.Integer`
    Integer,
    /// `boolean`
    Boolean,
    /// `java.lang.Boolean`
    BooleanBox,
    /// `android.graphics.Canvas`
    Canvas,
    /// Something else, for certain.
    Other,
}

/// A type reference's canonical JVM type, as far as it is one of [`Prim`]; `None` when the
/// source cannot tell (a simple name that may be a type alias or a type parameter).
fn canonical(f: &KtFile, ty: u32) -> Option<Prim> {
    let mut t = f.tree.first_child(ty)?;
    while f.tree.k(t) == K::ModifierList {
        t = f.tree.children(ty).find(|&c| f.tree.k(c) != K::ModifierList)?;
    }
    let nullable = f.tree.k(t) == K::NullableType;
    if nullable {
        t = f.tree.first_child(t)?;
    }
    if f.tree.k(t) != K::UserType {
        return Some(Prim::Other);
    }
    if f.tree.descendants(t).any(|i| f.tree.k(i) == K::TypeArgumentList) {
        return Some(Prim::Other);
    }
    let path = f.text(t);
    if path.contains(&b'.') {
        return Some(match path {
            b"kotlin.Int" if nullable => Prim::Integer,
            b"kotlin.Int" => Prim::Int,
            b"kotlin.Boolean" if nullable => Prim::BooleanBox,
            b"kotlin.Boolean" => Prim::Boolean,
            b"java.lang.Integer" => Prim::Integer,
            b"java.lang.Boolean" => Prim::BooleanBox,
            b"android.graphics.Canvas" => Prim::Canvas,
            p if p.starts_with(b"kotlin.") || p.starts_with(b"java.") || p.starts_with(b"android.") => Prim::Other,
            _ => return None,
        });
    }
    if let Some(fq) = imported(f, path) {
        return Some(match fq {
            b"java.lang.Integer" => Prim::Integer,
            b"java.lang.Boolean" => Prim::BooleanBox,
            b"android.graphics.Canvas" => Prim::Canvas,
            b"kotlin.Int" if nullable => Prim::Integer,
            b"kotlin.Int" => Prim::Int,
            b"kotlin.Boolean" if nullable => Prim::BooleanBox,
            b"kotlin.Boolean" => Prim::Boolean,
            p if p.starts_with(b"kotlin.") || p.starts_with(b"java.") || p.starts_with(b"android.") => Prim::Other,
            _ => return None,
        });
    }
    match path {
        b"Int" if nullable => Some(Prim::Integer),
        b"Int" => Some(Prim::Int),
        b"Boolean" if nullable => Some(Prim::BooleanBox),
        b"Boolean" => Some(Prim::Boolean),
        b"Integer" => Some(Prim::Integer),
        b"Canvas" if refers_to(f, b"Canvas", "android.graphics.Canvas") => Some(Prim::Canvas),
        _ => None,
    }
}

/// What a constructor call constructs, where the source says it is one.
enum Ctor<'a> {
    /// A Java class, by its fully qualified name (as written or imported).
    Java(&'a [u8]),
    /// A Kotlin built-in class.
    Builtin,
}

fn constructed<'a>(f: &KtFile<'a>, n: u32) -> Option<Ctor<'a>> {
    let callee = f.tree.first_child(n)?;
    if f.tree.k(callee) != K::NameRef {
        return None;
    }
    let name = f.text(callee);
    let capital = name.first().is_some_and(|b| b.is_ascii_uppercase());
    let parent = f.tree.parent_of(n);
    if let Some(q) = parent.filter(|&q| matches!(f.tree.k(q), K::DotQualified | K::SafeQualified)) {
        let (receiver, selector) = qualified_parts(f, q)?;
        if selector != n {
            return bare(f, n, name, capital);
        }
        // `android.graphics.Paint()`: a package path, then the class.
        if f.tree.k(q) != K::DotQualified || !capital || !is_package_path(f, receiver) {
            return None;
        }
        let (start, _) = f.span(receiver);
        let (_, end) = f.span(callee);
        let fq = &f.src[start as usize..end as usize];
        if fq.starts_with(b"android.") || fq.starts_with(b"java.") || fq.starts_with(b"javax.") {
            return Some(Ctor::Java(fq));
        }
        return None;
    }
    bare(f, n, name, capital)
}

/// An unqualified `Name(…)`.
fn bare<'a>(f: &KtFile<'a>, _n: u32, name: &'a [u8], capital: bool) -> Option<Ctor<'a>> {
    if !capital {
        return None;
    }
    if let Some(path) = imported(f, name) {
        let last = path.rsplit(|&b| b == b'.').next().unwrap_or(path);
        let java = path.starts_with(b"android.") || path.starts_with(b"java.") || path.starts_with(b"javax.");
        return if java && last.first().is_some_and(|b| b.is_ascii_uppercase()) { Some(Ctor::Java(path)) } else { None };
    }
    match name {
        b"IntArray" | b"LongArray" | b"ShortArray" | b"ByteArray" | b"CharArray" | b"FloatArray" | b"DoubleArray" | b"BooleanArray" | b"Array" | b"Any" => {
            Some(Ctor::Builtin)
        }
        b"Integer" => Some(Ctor::Java(b"java.lang.Integer")),
        b"Character" => Some(Ctor::Java(b"java.lang.Character")),
        b"SparseArray" if refers_to(f, b"SparseArray", "android.util.SparseArray") => Some(Ctor::Java(b"android.util.SparseArray")),
        _ => None,
    }
}

/// `a.b.c` made of lower-case simple names only.
fn is_package_path(f: &KtFile, n: u32) -> bool {
    match f.tree.k(n) {
        K::NameRef => f.text(n).first().is_some_and(|b| b.is_ascii_lowercase()),
        K::DotQualified => qualified_parts(f, n).is_some_and(|(r, s)| f.tree.k(s) == K::NameRef && is_package_path(f, s) && is_package_path(f, r)),
        _ => false,
    }
}

/// Where lint reports a call: with its receiver when it is a qualified expression's selector.
fn location(f: &KtFile, n: u32) -> u32 {
    if let Some(q) = f.tree.parent_of(n) {
        if matches!(f.tree.k(q), K::DotQualified | K::SafeQualified) && qualified_parts(f, q).is_some_and(|(_, s)| s == n) {
            return f.span(q).0;
        }
    }
    f.span(n).0
}

/// `throw Foo()` and `throw a.Foo()` (lint's check, parentheses skipped only below the
/// qualified expression).
fn thrown(f: &KtFile, n: u32) -> bool {
    let mut p = f.tree.parent_of(n);
    while let Some(c) = p.filter(|&c| f.tree.k(c) == K::Parenthesized) {
        p = f.tree.parent_of(c);
    }
    let Some(p) = p else { return false };
    match f.tree.k(p) {
        K::Throw => true,
        K::DotQualified | K::SafeQualified => f.tree.parent_of(p).is_some_and(|g| f.tree.k(g) == K::Throw),
        _ => false,
    }
}

/// Whether a declaration is a member of a file or class (a `UMethod`/`UField` to lint).
fn is_member(f: &KtFile, decl: u32) -> bool {
    matches!(f.tree.parent_of(decl).map(|p| f.tree.k(p)), Some(K::File) | Some(K::ClassBody))
}

/// Whether the nearest enclosing `UMethod` is a blocked method.
fn enclosing_method(f: &KtFile, n: u32) -> Flag {
    let mut cur = f.tree.parent_of(n);
    while let Some(c) = cur {
        match f.tree.k(c) {
            K::Fun if is_member(f, c) => return blocked(f, c),
            K::PropertyAccessor | K::SecondaryConstructor | K::ClassInitializer => return Flag::No,
            K::ValueParameter if f.tree.parent_of(c).and_then(|l| f.tree.parent_of(l)).is_some_and(|p| f.tree.k(p) == K::PrimaryConstructor) => {
                return if f.own_token(c, T::Val).is_some() || f.own_token(c, T::Var).is_some() { Flag::Unknown } else { Flag::No };
            }
            K::File => return Flag::No,
            _ => {}
        }
        cur = f.tree.parent_of(c);
    }
    Flag::No
}

/// lint's `isLazilyInitialized`.
fn lazily_initialized(f: &KtFile, n: u32) -> Flag {
    let mut prev = n;
    let mut cur = f.tree.parent_of(n);
    while let Some(c) = cur {
        match f.tree.k(c) {
            K::Fun if is_member(f, c) => return Flag::No,
            K::PropertyAccessor | K::SecondaryConstructor | K::ClassInitializer | K::PrimaryConstructor | K::File => return Flag::No,
            K::If => return guarded(f, c),
            // `a ?: b` is a block with a synthetic `if (tmp != null) tmp else b` in UAST.
            K::Binary if f.op_kind(c) == T::Elvis && f.tree.last_child(c) == Some(prev) => return Flag::No,
            _ => {}
        }
        prev = c;
        cur = f.tree.parent_of(c);
    }
    Flag::No
}

/// Whether an `if` guards a lazy initialization: its `then` assigns a name its condition reads.
fn guarded(f: &KtFile, iff: u32) -> Flag {
    let mut known: Vec<&[u8]> = Vec::new();
    let mut maybe: Vec<&[u8]> = Vec::new();
    if let Some(then) = f.tree.child(iff, K::Then) {
        for i in f.tree.descendants(then) {
            if f.tree.k(i) != K::Binary || !matches!(f.op_kind(i), T::Eq | T::PlusEq | T::MinusEq | T::MulEq | T::DivEq | T::PercEq) {
                continue;
            }
            let Some(lhs) = f.tree.first_child(i) else { continue };
            match f.tree.k(lhs) {
                K::NameRef => known.push(unquote(f.text(lhs))),
                // Counted by lint only if it resolves to a Java field.
                K::DotQualified | K::SafeQualified => {
                    if let Some((r, s)) = qualified_parts(f, lhs) {
                        if f.tree.k(s) == K::NameRef && !(f.tree.k(r) == K::This && f.tree.first_child(r).is_none() && own_kotlin_property(f, iff, f.text(s))) {
                            maybe.push(unquote(f.text(s)));
                        }
                    }
                }
                _ => {}
            }
        }
    }
    if known.is_empty() && maybe.is_empty() {
        return Flag::No;
    }
    let mut refs: Vec<&[u8]> = Vec::new();
    if let Some(cond) = f.tree.child(iff, K::Condition).and_then(|c| f.tree.first_child(c)) {
        referenced(f, cond, &mut refs);
    }
    if refs.is_empty() {
        return Flag::No;
    }
    if known.iter().any(|k| refs.contains(k)) {
        Flag::Yes
    } else if maybe.iter().any(|m| refs.contains(m)) {
        Flag::Unknown
    } else {
        Flag::No
    }
}

/// Whether `this.name` near `n` is a plain Kotlin property of the nearest enclosing class: UAST
/// resolves it to the property, not to a `PsiField`, so lint does not count the assignment.
fn own_kotlin_property(f: &KtFile, n: u32, name: &[u8]) -> bool {
    let mut cur = f.tree.parent_of(n);
    while let Some(c) = cur {
        if matches!(f.tree.k(c), K::Class | K::ObjectDeclaration) {
            return members(f, c).any(|m| {
                f.tree.k(m) == K::Property
                    && f.name_node(m).is_some_and(|x| f.text(x) == name)
                    && !f.has_annotation(m, &[b"JvmField"])
                    && !f.has_modifier(m, Soft::Lateinit)
                    && !f.has_modifier(m, Soft::Const)
            });
        }
        cur = f.tree.parent_of(c);
    }
    false
}

/// lint's `addReferencedVariables`.
fn referenced<'a>(f: &KtFile<'a>, e: u32, out: &mut Vec<&'a [u8]>) {
    match f.tree.k(e) {
        K::Binary if f.op_kind(e) != T::Elvis => {
            for c in f.tree.children(e) {
                if f.tree.k(c) != K::OperationRef {
                    referenced(f, c, out);
                }
            }
        }
        K::Prefix => {
            if let Some(c) = f.tree.last_child(e) {
                referenced(f, c, out);
            }
        }
        K::Postfix => {
            if let Some(c) = f.tree.first_child(e) {
                referenced(f, c, out);
            }
        }
        K::Parenthesized => {
            if let Some(c) = f.tree.last_child(e) {
                referenced(f, c, out);
            }
        }
        K::NameRef => out.push(unquote(f.text(e))),
        K::DotQualified | K::SafeQualified => {
            let Some((r, s)) = qualified_parts(f, e) else { return };
            if f.tree.k(s) != K::NameRef {
                return;
            }
            match f.tree.k(r) {
                K::This | K::Super => out.push(unquote(f.text(s))),
                // `::field.isInitialized`, without a receiver before `::`.
                K::CallableRef if f.text(s) == b"isInitialized" => {
                    let mut kids = f.tree.children(r);
                    if let (Some(only), None) = (kids.next(), kids.next()) {
                        if f.tree.k(only) == K::NameRef {
                            out.push(unquote(f.text(only)));
                        }
                    }
                }
                _ => {}
            }
        }
        _ => {}
    }
}

/// A name without its backticks.
fn unquote(s: &[u8]) -> &[u8] {
    if s.len() >= 2 && s[0] == b'`' && s[s.len() - 1] == b'`' {
        &s[1..s.len() - 1]
    } else {
        s
    }
}
