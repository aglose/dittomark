//! detekt `UnusedPrivateClass` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/UnusedPrivateClass.kt
//! Default options: {"aliases": ["unused"]}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnusedPrivateClass",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &["unused"],
};

#[derive(Default)]
pub struct Rule;

/// A private class of the file, and whether something names it.
struct Private<'a> {
    node: u32,
    name: &'a [u8],
    used: bool,
}

/// What detekt's `namedClasses` set is asked: a string was added to it; is it a class's name?
struct Names<'a> {
    classes: Vec<Private<'a>>,
    unused: usize,
}

impl Names<'_> {
    #[inline]
    fn add(&mut self, text: &[u8]) {
        for c in self.classes.iter_mut() {
            if !c.used && c.name == text {
                c.used = true;
                self.unused -= 1;
            }
        }
    }
}

fn unquoted(text: &[u8]) -> &[u8] {
    if text.len() >= 2 && text[0] == b'`' && text[text.len() - 1] == b'`' {
        &text[1..text.len() - 1]
    } else {
        text
    }
}

/// detekt's `looksLikeAClassName`: the first UTF-16 unit is an upper-case letter.
fn looks_like_a_class_name(text: &[u8]) -> bool {
    match text.first() {
        None => false,
        Some(b) if b.is_ascii() => b.is_ascii_uppercase(),
        Some(_) => std::str::from_utf8(text).ok().and_then(|s| s.chars().next()).map_or(false, |c| (c as u32) <= 0xFFFF && c.is_uppercase()),
    }
}

fn is_private_class(f: &KtFile, n: u32) -> bool {
    // `KtClass`: a class, an interface, or an enum entry.
    matches!(f.tree.k(n), K::Class | K::EnumEntry) && f.has_modifier(n, Soft::Private)
}

fn is_type_element(k: K) -> bool {
    matches!(k, K::UserType | K::NullableType | K::FunctionType | K::DynamicType | K::IntersectionType)
}

/// `KtTypeReference.typeElement` / `KtNullableType.innerType`: the type inside.
fn type_element(f: &KtFile, n: u32) -> Option<u32> {
    f.tree.children(n).find(|&c| is_type_element(f.tree.k(c)))
}

/// One type argument, as detekt's `registerAccess` treats each of `typeArgumentsAsTypes`: the
/// text of the argument, or of what is inside its `?`; and only an argument that is not
/// nullable is registered in turn. So `List<List<Foo>?>` does not register `Foo`.
fn register_argument(f: &KtFile, arg: u32, names: &mut Names) {
    let inner = type_element(f, arg).filter(|&t| f.tree.k(t) == K::NullableType).and_then(|t| type_element(f, t));
    match inner {
        Some(i) => names.add(f.text(i)),
        None => {
            names.add(f.text(arg));
            register_access(f, arg, names);
        }
    }
}

/// `KtTypeElement.typeArgumentsAsTypes`, each handed to `register_argument`.
fn register_arguments(f: &KtFile, element: u32, names: &mut Names) {
    let tree = f.tree;
    match tree.k(element) {
        K::UserType => {
            // Its own type arguments, not those of its qualifier. A star projection has no type.
            let Some(list) = tree.child(element, K::TypeArgumentList) else { return };
            for projection in tree.children(list) {
                if let Some(t) = tree.child(projection, K::TypeReference) {
                    register_argument(f, t, names);
                }
            }
        }
        K::NullableType => {
            if let Some(inner) = type_element(f, element) {
                register_arguments(f, inner, names);
            }
        }
        K::FunctionType => {
            // Context receivers, receiver, parameters, return type. In PSI the context list is
            // inside the function type; here it is the function type's sibling.
            let siblings = tree.parent_of(element).map(|p| tree.children(p)).into_iter().flatten().take_while(|&c| c < element);
            for list in siblings.chain(tree.children(element)).filter(|&c| tree.k(c) == K::ContextReceiverList) {
                for t in tree.children(list).filter(|&c| tree.k(c) == K::TypeReference) {
                    register_argument(f, t, names);
                }
            }
            for c in tree.children(element) {
                match tree.k(c) {
                    // PSI has a type reference inside the receiver; here the receiver is it.
                    K::FunctionTypeReceiver | K::TypeReference => register_argument(f, c, names),
                    K::ValueParameterList => {
                        for p in tree.children(c) {
                            if let Some(t) = tree.child(p, K::TypeReference) {
                                register_argument(f, t, names);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        // Dynamic and intersection types have none.
        _ => {}
    }
}

/// detekt's `registerAccess(typeReference)`: the names a type reference adds to `namedClasses`.
fn register_access(f: &KtFile, type_ref: u32, names: &mut Names) {
    let tree = f.tree;
    let element = type_element(f, type_ref);
    // The reference as written (`Foo`), or what is inside its `?` (`Foo` of `Foo?`).
    let inner = element.filter(|&t| tree.k(t) == K::NullableType).and_then(|t| type_element(f, t));
    match inner {
        Some(i) => names.add(f.text(i)),
        None => names.add(f.text(type_ref)),
    }
    // The class named by a type with arguments or a qualifier (`Foo` of `a.Foo<Any>?`).
    if let Some(user) = inner.or(element).filter(|&t| tree.k(t) == K::UserType) {
        if let Some(name) = tree.child(user, K::NameRef) {
            names.add(unquoted(f.text(name)));
        }
    }
    // Its type arguments (`Foo` of `List<Foo>`), and theirs.
    if let Some(e) = element {
        register_arguments(f, e, names);
    }
}

/// The first type reference after a declaration's own `:` (`KtCallableDeclaration.typeReference`
/// of a function or property: the return type, never the receiver).
fn type_after_colon(f: &KtFile, decl: u32) -> Option<u32> {
    let colon = f.own_token(decl, T::Colon)?;
    f.tree.children(decl).find(|&c| f.tree.k(c) == K::TypeReference && f.tree.tok_start[c as usize] > colon)
}

/// The names of a package or import directive, in order, without backticks.
fn path_names<'a>(f: &'a KtFile<'a>, directive: u32) -> impl Iterator<Item = &'a [u8]> + 'a {
    let mut first = true;
    f.tok_range(directive).take_while(move |&t| f.tok(t).kind != T::As).filter_map(move |t| {
        let tok = f.tok(t);
        if tok.kind != T::Ident {
            return None;
        }
        // `import` is a soft keyword, so an identifier token; `package` is a hard one.
        if std::mem::take(&mut first) && tok.soft() == Soft::Import && f.tree.k(directive) == K::ImportDirective {
            return None;
        }
        Some(unquoted(f.tok_text(t)))
    })
}

/// `NameUtils.getScriptNameForFile`: the name of the class a script compiles to.
fn script_name(path: &str) -> String {
    let file = path.rsplit('/').next().unwrap_or(path);
    let stem = file.rsplit_once('.').map_or(file, |(s, _)| s);
    if stem.is_empty() {
        return "_".to_string();
    }
    let sanitized: String = stem.chars().map(|c| if c == '_' || c == '$' || c.is_alphanumeric() { c } else { '_' }).collect();
    let mut chars = sanitized.chars();
    let first = chars.next().unwrap();
    if first.is_alphabetic() || first == '_' || first == '$' {
        first.to_uppercase().chain(chars).collect()
    } else {
        format!("_{sanitized}")
    }
}

/// `KtNamedDeclaration.fqName` of a class, innermost name first; `None` where PSI has none: a
/// local class, or one inside an object literal.
fn fq_name(f: &KtFile, class: u32) -> Option<Vec<Vec<u8>>> {
    let tree = f.tree;
    let mut names: Vec<Vec<u8>> = Vec::new();
    let mut decl = class;
    loop {
        match tree.k(decl) {
            // A companion object without a name is called `Companion`.
            K::ObjectDeclaration => match f.name(decl) {
                Some(n) => names.push(n.to_vec()),
                None if is_companion(f, decl) && !is_top_level(f, decl) => names.push(b"Companion".to_vec()),
                None => return None,
            },
            _ => names.push(f.name(decl)?.to_vec()),
        }
        let mut parent = tree.parent_of(decl)?;
        if tree.k(parent) == K::ClassBody {
            parent = tree.parent_of(parent)?;
        }
        match tree.k(parent) {
            K::File => {
                // A script's declarations belong to the script's class.
                if f.path.ends_with(".kts") {
                    names.push(script_name(f.path).into_bytes());
                }
                if let Some(package) = tree.child(parent, K::PackageDirective) {
                    let at = names.len();
                    names.extend(path_names(f, package).map(|n| n.to_vec()));
                    names[at..].reverse();
                }
                return Some(names);
            }
            K::Class | K::EnumEntry | K::ObjectDeclaration | K::Fun => decl = parent,
            _ => return None,
        }
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class, K::EnumEntry]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        if !is_private_class(f, n) {
            return;
        }
        // The rule is about the file as a whole: the first private class does the work for all
        // of them, in one pass over the file.
        if (0..n).any(|m| is_private_class(f, m)) {
            return;
        }
        let mut names = Names { classes: Vec::new(), unused: 0 };
        for m in n..tree.len() {
            if is_private_class(f, m) {
                // `nameAsSafeName.identifier`.
                names.classes.push(Private { node: m, name: f.name(m).unwrap_or(b"<no name provided>"), used: false });
            }
        }
        names.unused = names.classes.len();

        // Everything detekt's `UnusedClassVisitor` adds to `namedClasses`, in any order.
        for m in 0..tree.len() {
            if names.unused == 0 {
                return;
            }
            match tree.k(m) {
                // The supertypes of a class or object.
                K::Class | K::ObjectDeclaration => {
                    if let Some(list) = tree.child(m, K::SuperTypeList) {
                        for entry in tree.children(list) {
                            if let Some(t) = tree.child(entry, K::TypeReference) {
                                register_access(f, t, &mut names);
                            }
                        }
                    }
                }
                // An annotation's type, as written: `@Foo`, but neither `@a.Foo` nor `@Foo<Int>`.
                // (The parser puts an annotation's type arguments beside its type reference;
                // in PSI they are inside it, so with them the text is never a plain name.)
                K::AnnotationEntry => {
                    if let Some(t) = tree.child(m, K::TypeReference) {
                        if tree.child(m, K::TypeArgumentList).is_none() {
                            names.add(f.text(t));
                        }
                    }
                }
                // The type of a parameter (of a function, constructor, lambda, catch, setter,
                // function type), of a property, a function's return type (not its receiver's).
                K::ValueParameter => {
                    if let Some(t) = tree.child(m, K::TypeReference) {
                        register_access(f, t, &mut names);
                    }
                }
                K::Fun | K::Property => {
                    if let Some(t) = type_after_colon(f, m) {
                        register_access(f, t, &mut names);
                    }
                }
                // A function type's return type; `x as T`; `x is T` (but not a `when` branch's
                // `is T`, which is no `KtIsExpression`).
                K::FunctionType | K::BinaryWithType | K::IsExpr => {
                    if let Some(t) = tree.child(m, K::TypeReference) {
                        register_access(f, t, &mut names);
                    }
                }
                // A call's callee as written, and its type arguments.
                K::Call => {
                    if let Some(callee) = tree.first_child(m) {
                        names.add(f.text(callee));
                    }
                    if let Some(list) = tree.child(m, K::TypeArgumentList) {
                        for projection in tree.children(list) {
                            if let Some(t) = tree.child(projection, K::TypeReference) {
                                register_access(f, t, &mut names);
                            }
                        }
                    }
                }
                // `Foo::bar`, `Foo::class`, `::Foo`: a receiver or a referenced callable that is
                // a plain name starting with a capital.
                K::CallableRef | K::ClassLiteral => {
                    let mut kids = tree.children(m);
                    let first = kids.next();
                    let has_receiver = first.map_or(false, |c| tree.tok_start[c as usize] == tree.tok_start[m as usize]);
                    if let Some(r) = first.filter(|&c| has_receiver && tree.k(c) == K::NameRef) {
                        let text = f.text(r);
                        if looks_like_a_class_name(text) {
                            names.add(text);
                        }
                    }
                    if tree.k(m) == K::CallableRef {
                        let callable = if has_receiver { kids.next() } else { first };
                        if let Some(c) = callable.filter(|&c| tree.k(c) == K::NameRef) {
                            let name = unquoted(f.text(c));
                            if looks_like_a_class_name(name) {
                                names.add(name);
                            }
                        }
                    }
                }
                // `Foo.bar`: a receiver that is a plain name starting with a capital.
                K::DotQualified => {
                    if let Some(r) = tree.first_child(m).filter(|&c| tree.k(c) == K::NameRef) {
                        let text = f.text(r);
                        if looks_like_a_class_name(text) {
                            names.add(text);
                        }
                    }
                }
                // The path of a package or import directive is a dot-qualified expression in
                // PSI too: of `import Foo.Bar.baz` the innermost receiver is `Foo`. (A path of
                // one name, `import Foo.*`, is a plain reference.)
                K::PackageDirective | K::ImportDirective => {
                    let mut toks = f.tok_range(m).filter(|&t| f.tok(t).kind == T::Ident);
                    let mut first = toks.next();
                    if tree.k(m) == K::ImportDirective && first.map_or(false, |t| f.tok(t).soft() == Soft::Import) {
                        first = toks.next();
                    }
                    if let (Some(first), Some(_)) = (first, toks.next()) {
                        let text = f.tok_text(first);
                        if looks_like_a_class_name(text) {
                            names.add(text);
                        }
                    }
                }
                _ => {}
            }
        }

        // A class nothing names is still used if an import and its fully qualified name agree
        // on every segment they both have: `import a.b.*` uses every class of package `a.b`,
        // and `import a.b.Outer.Inner.X` uses the private class `a.b.Outer.Inner`.
        let imports = tree.child(0, K::ImportList);
        for class in &names.classes {
            if class.used {
                continue;
            }
            let mut imported = false;
            if let (Some(list), Some(fq)) = (imports, fq_name(f, class.node)) {
                imported = tree.children(list).any(|import| {
                    let mut segments = path_names(f, import).peekable();
                    segments.peek().is_some() && segments.zip(fq.iter().rev()).all(|(a, b)| a == b.as_slice())
                });
            }
            if !imported {
                // `Entity.from(klass)`: the class as PSI has it, starting at its doc comment.
                out.at(class.node, psi_start(f, class.node), format!("Private class {} is unused.", String::from_utf8_lossy(class.name)));
            }
        }
    }
}
