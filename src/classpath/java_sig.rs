//! Java types as class files write them, read as Kotlin sees them.
//!
//! A descriptor (`(ILjava/lang/String;)V`) and a generic signature (the `Signature` attribute:
//! `<T:Ljava/lang/Object;>(Ljava/util/List<+TT;>;)TT;`) share a grammar, the descriptor being the
//! part without type arguments and type variables; one parser reads both. Class names are mapped
//! the way the Kotlin compiler maps them (`JavaToKotlinClassMap`): `java.lang.String` is
//! `kotlin.String`, `java.util.List` is `kotlin.collections.MutableList`, `int` is `kotlin.Int`.
//! A reference type from Java is neither nullable nor not: `Null::Platform`.

use super::classfile::{mutf8, Inner};
use super::{Null, Res, Ty, TyArg, TypeParam, Variance};

/// What turns a JVM class name into the name Kotlin code uses: the nested classes the class file
/// knows of (its `InnerClasses`), since `a/b/C$D` may be `a.b.C.D` or a class really named `C$D`.
pub(crate) struct JavaNames<'a> {
    pub inner: &'a [Inner<'a>],
    /// Whether a class with this internal name is on the classpath. Asked for a name with a `$`
    /// that `inner` does not list (a compiler need not list a class it only names in a signature).
    pub exists: &'a dyn Fn(&[u8]) -> bool,
}

impl JavaNames<'_> {
    /// Appends the dotted name of the class with this internal name: `java.util.Map.Entry` for
    /// `java/util/Map$Entry`. No mapping to Kotlin's classes.
    pub(crate) fn dotted(&self, internal: &[u8], out: &mut String) {
        self.dotted_at(internal, out, 0)
    }

    fn dotted_at(&self, internal: &[u8], out: &mut String, depth: u32) {
        if depth < 32 && internal.contains(&b'$') {
            if let Some(e) = self.inner.iter().find(|e| e.name == internal) {
                // No outer class or no name: a local or anonymous class, which keeps its JVM name.
                if let (Some(outer), Some(simple)) = (e.outer, e.simple) {
                    self.dotted_at(outer, out, depth + 1);
                    out.push('.');
                    out.push_str(&mutf8(simple));
                    return;
                }
            } else if let Some(at) = (1..internal.len() - 1).rev().find(|&i| internal[i] == b'$' && (self.exists)(&internal[..i])) {
                // Not listed, but the class before the `$` exists: nested in it.
                self.dotted_at(&internal[..at], out, depth + 1);
                out.push('.');
                out.push_str(&mutf8(&internal[at + 1..]));
                return;
            }
        }
        let from = out.len();
        out.push_str(&mutf8(internal));
        if internal.contains(&b'/') {
            // Only ASCII is replaced by ASCII: the string stays valid.
            let tail = out.split_off(from);
            out.push_str(&tail.replace('/', "."));
        }
    }

    /// The Kotlin name of the class with this internal name: mapped if Kotlin has a class of its
    /// own for it, else its dotted name.
    pub(crate) fn kotlin_fq(&self, internal: &[u8]) -> Box<str> {
        if let Some(mapped) = map_java(internal) {
            return mapped.into();
        }
        if let Some(n) = internal.strip_prefix(b"kotlin/jvm/functions/Function") {
            // `Function0`..`Function22` are Kotlin's function types; `FunctionN` is not mapped.
            if !n.is_empty() && n.iter().all(u8::is_ascii_digit) {
                return format!("kotlin.Function{}", mutf8(n)).into();
            }
        }
        let mut s = String::with_capacity(internal.len());
        self.dotted(internal, &mut s);
        s.into()
    }
}

/// `JavaToKotlinClassMap.mapJavaToKotlin`, with the mutable collection where there are two.
fn map_java(internal: &[u8]) -> Option<&'static str> {
    let rest = internal.strip_prefix(b"java/")?;
    Some(match rest {
        b"lang/Object" => "kotlin.Any",
        b"lang/String" => "kotlin.String",
        b"lang/CharSequence" => "kotlin.CharSequence",
        b"lang/Throwable" => "kotlin.Throwable",
        b"lang/Cloneable" => "kotlin.Cloneable",
        b"lang/Number" => "kotlin.Number",
        b"lang/Comparable" => "kotlin.Comparable",
        b"lang/Enum" => "kotlin.Enum",
        b"lang/annotation/Annotation" => "kotlin.Annotation",
        b"lang/Iterable" => "kotlin.collections.MutableIterable",
        b"util/Iterator" => "kotlin.collections.MutableIterator",
        b"util/Collection" => "kotlin.collections.MutableCollection",
        b"util/List" => "kotlin.collections.MutableList",
        b"util/Set" => "kotlin.collections.MutableSet",
        b"util/ListIterator" => "kotlin.collections.MutableListIterator",
        b"util/Map" => "kotlin.collections.MutableMap",
        b"util/Map$Entry" => "kotlin.collections.MutableMap.MutableEntry",
        b"lang/Byte" => "kotlin.Byte",
        b"lang/Short" => "kotlin.Short",
        b"lang/Integer" => "kotlin.Int",
        b"lang/Long" => "kotlin.Long",
        b"lang/Character" => "kotlin.Char",
        b"lang/Float" => "kotlin.Float",
        b"lang/Double" => "kotlin.Double",
        b"lang/Boolean" => "kotlin.Boolean",
        _ => return None,
    })
}

fn is_flex_mut_java(internal: &[u8]) -> bool {
    matches!(
        internal,
        b"java/lang/Iterable"
            | b"java/util/Iterator"
            | b"java/util/Collection"
            | b"java/util/List"
            | b"java/util/Set"
            | b"java/util/ListIterator"
            | b"java/util/Map"
            | b"java/util/Map$Entry"
    )
}

fn class(fq: &str, args: Vec<TyArg>, null: Null) -> Ty {
    Ty::Class { fq: fq.into(), args, null, ext_fn: false, suspend_fn: false, flex_mut: false }
}

/// The Kotlin class of a primitive type's descriptor letter, and of an array of it.
fn primitive(letter: u8) -> Option<(&'static str, &'static str)> {
    Some(match letter {
        b'B' => ("kotlin.Byte", "kotlin.ByteArray"),
        b'C' => ("kotlin.Char", "kotlin.CharArray"),
        b'D' => ("kotlin.Double", "kotlin.DoubleArray"),
        b'F' => ("kotlin.Float", "kotlin.FloatArray"),
        b'I' => ("kotlin.Int", "kotlin.IntArray"),
        b'J' => ("kotlin.Long", "kotlin.LongArray"),
        b'S' => ("kotlin.Short", "kotlin.ShortArray"),
        b'Z' => ("kotlin.Boolean", "kotlin.BooleanArray"),
        _ => return None,
    })
}

/// A parameter of a method signature: its type, and where its text starts (a vararg parameter is
/// read again from there, without the array).
pub(crate) struct SigParam {
    pub ty: Ty,
    pub at: usize,
}

/// A descriptor or signature being read.
pub(crate) struct Sig<'a> {
    s: &'a [u8],
    p: usize,
    names: &'a JavaNames<'a>,
    depth: u32,
}

impl<'a> Sig<'a> {
    pub(crate) fn new(s: &'a [u8], names: &'a JavaNames<'a>) -> Sig<'a> {
        Sig { s, p: 0, names, depth: 0 }
    }

    pub(crate) fn at(s: &'a [u8], p: usize, names: &'a JavaNames<'a>) -> Sig<'a> {
        Sig { s, p, names, depth: 0 }
    }

    fn peek(&self) -> u8 {
        self.s.get(self.p).copied().unwrap_or(0)
    }

    /// The bytes up to the next of `stops`, which is left unread.
    fn until(&mut self, stops: &[u8]) -> Res<&'a [u8]> {
        let from = self.p;
        while !stops.contains(&self.peek()) {
            if self.p >= self.s.len() {
                return Err("java signature: unexpected end");
            }
            self.p += 1;
        }
        Ok(&self.s[from..self.p])
    }

    fn expect(&mut self, c: u8) -> Res<()> {
        if self.peek() != c {
            return Err("java signature: unexpected character");
        }
        self.p += 1;
        Ok(())
    }

    /// A type: a primitive, `V`, an array, a class type or a type variable.
    pub(crate) fn ty(&mut self) -> Res<Ty> {
        self.depth += 1;
        if self.depth > 64 {
            return Err("java signature: nested too deep");
        }
        let c = self.peek();
        let ty = match c {
            b'V' => {
                self.p += 1;
                class("kotlin.Unit", Vec::new(), Null::NotNull)
            }
            b'[' => {
                self.p += 1;
                match primitive(self.peek()) {
                    Some((_, array)) => {
                        self.p += 1;
                        class(array, Vec::new(), Null::Platform)
                    }
                    None => {
                        let element = self.ty()?;
                        class("kotlin.Array", vec![TyArg { variance: Variance::Inv, ty: element }], Null::Platform)
                    }
                }
            }
            b'T' => {
                self.p += 1;
                let name = self.until(b";")?;
                self.p += 1;
                Ty::Param { name: mutf8(name).into(), null: Null::Platform }
            }
            b'L' => self.class_type()?,
            _ => match primitive(c) {
                Some((kotlin, _)) => {
                    self.p += 1;
                    class(kotlin, Vec::new(), Null::NotNull)
                }
                None => return Err("java signature: unknown type"),
            },
        };
        self.depth -= 1;
        Ok(ty)
    }

    /// `Lpkg/Outer<A>.Inner<B>;`.
    fn class_type(&mut self) -> Res<Ty> {
        self.p += 1;
        let name = self.until(b"<;.")?;
        let mut args = if self.peek() == b'<' { self.type_args()? } else { Vec::new() };
        let mut nested: Option<Vec<u8>> = None;
        while self.peek() == b'.' {
            self.p += 1;
            let simple = self.until(b"<;.")?;
            let n = nested.get_or_insert_with(|| name.to_vec());
            n.push(b'$');
            n.extend_from_slice(simple);
            // The arguments of the inner class come first, then those of the classes around it.
            let own = if self.peek() == b'<' { self.type_args()? } else { Vec::new() };
            let outer = std::mem::replace(&mut args, own);
            args.extend(outer);
        }
        self.expect(b';')?;
        let raw = nested.as_deref().unwrap_or(name);
        let fq = self.names.kotlin_fq(raw);
        Ok(Ty::Class { fq: fq.into(), args, null: Null::Platform, ext_fn: false, suspend_fn: false, flex_mut: is_flex_mut_java(raw) })
    }

    /// `<...>`: each argument a type, `+` or `-` and a type (`? extends`, `? super`), or `*`.
    fn type_args(&mut self) -> Res<Vec<TyArg>> {
        self.p += 1;
        let mut args = Vec::new();
        while self.peek() != b'>' {
            let variance = match self.peek() {
                b'*' => {
                    self.p += 1;
                    args.push(TyArg { variance: Variance::Star, ty: Ty::Unknown });
                    continue;
                }
                b'+' => Variance::Out,
                b'-' => Variance::In,
                _ => Variance::Inv,
            };
            if variance != Variance::Inv {
                self.p += 1;
            }
            args.push(TyArg { variance, ty: self.ty()? });
        }
        self.p += 1;
        Ok(args)
    }

    /// `<T:Bound;U::Interface;>`, if the signature starts with one. A bound of `Object` says
    /// nothing and is left out.
    pub(crate) fn type_params(&mut self) -> Res<Vec<TypeParam>> {
        let mut out = Vec::new();
        if self.peek() != b'<' {
            return Ok(out);
        }
        self.p += 1;
        while self.peek() != b'>' {
            let name = self.until(b":")?;
            let mut bounds = Vec::new();
            while self.peek() == b':' {
                self.p += 1;
                // The class bound may be empty (`T::Ljava/lang/Comparable;`).
                if matches!(self.peek(), b'L' | b'T' | b'[') {
                    let object = self.s[self.p..].starts_with(b"Ljava/lang/Object;");
                    let bound = self.ty()?;
                    if !object {
                        bounds.push(bound);
                    }
                }
            }
            out.push(TypeParam { name: mutf8(name).into(), bounds, variance: Variance::Inv });
        }
        self.p += 1;
        Ok(out)
    }

    /// A class signature: type parameters, then the superclass and the interfaces.
    pub(crate) fn class_sig(&mut self) -> Res<(Vec<TypeParam>, Vec<Ty>)> {
        let params = self.type_params()?;
        let mut supers = Vec::new();
        while self.p < self.s.len() {
            supers.push(self.ty()?);
        }
        Ok((params, supers))
    }

    /// A method descriptor or signature: type parameters, parameters, the result. What may
    /// follow (`^` and the exceptions thrown) is not read.
    pub(crate) fn method_sig(&mut self) -> Res<(Vec<TypeParam>, Vec<SigParam>, Ty)> {
        let type_params = self.type_params()?;
        self.expect(b'(')?;
        let mut params = Vec::new();
        while self.peek() != b')' {
            let at = self.p;
            params.push(SigParam { ty: self.ty()?, at });
        }
        self.p += 1;
        let ret = self.ty()?;
        Ok((type_params, params, ret))
    }
}

/// How many parameters a method descriptor has.
pub(crate) fn count_params(desc: &[u8]) -> usize {
    let mut n = 0;
    let mut i = 1;
    while i < desc.len() && desc[i] != b')' {
        while desc[i] == b'[' && i + 1 < desc.len() {
            i += 1;
        }
        if desc[i] == b'L' {
            while i < desc.len() && desc[i] != b';' {
                i += 1;
            }
        }
        i += 1;
        n += 1;
    }
    n
}
