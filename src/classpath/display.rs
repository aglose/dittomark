//! Declarations as text, in Kotlin's syntax: for the dump tool, for tests and for debugging.
//! A platform type is written `String!`, an unknown one `???`.

use super::{callable_flags as cf, class_flags as kf};
use super::{Callable, CallableKind, Class, ClassKind, Null, Ty, TyArg, TypeParam, Variance};
use std::fmt::{self, Display, Formatter, Write};

impl Display for Ty {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let mark = |null: &Null| match null {
            Null::NotNull => "",
            Null::Nullable => "?",
            Null::Platform => "!",
        };
        match self {
            Ty::Unknown => f.write_str("???"),
            Ty::Param { name, null } => write!(f, "{name}{}", mark(null)),
            Ty::Class { fq, args, null, ext_fn, suspend_fn, .. } => {
                // A function type, if the class is one and has an argument for each parameter.
                let arity = fq
                    .strip_prefix("kotlin.Function")
                    .or_else(|| fq.strip_prefix("kotlin.coroutines.SuspendFunction"))
                    .and_then(|n| n.parse::<usize>().ok())
                    .filter(|&n| args.len() == n + 1 && !(*ext_fn && n == 0));
                let Some(arity) = arity else {
                    f.write_str(fq)?;
                    if !args.is_empty() {
                        f.write_char('<')?;
                        list(f, args)?;
                        f.write_char('>')?;
                    }
                    return f.write_str(mark(null));
                };
                let wrap = *null != Null::NotNull;
                if wrap {
                    f.write_char('(')?;
                }
                if *suspend_fn {
                    f.write_str("suspend ")?;
                }
                let mut params = &args[..arity];
                if *ext_fn {
                    write!(f, "{}.", params[0].ty)?;
                    params = &params[1..];
                }
                f.write_char('(')?;
                list(f, params)?;
                write!(f, ") -> {}", args[arity])?;
                if wrap {
                    write!(f, "){}", mark(null))?;
                }
                Ok(())
            }
        }
    }
}

impl Display for TyArg {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self.variance {
            Variance::Star => f.write_char('*'),
            Variance::In => write!(f, "in {}", self.ty),
            Variance::Out => write!(f, "out {}", self.ty),
            Variance::Inv => self.ty.fmt(f),
        }
    }
}

/// Items separated by `, `.
fn list<T: Display>(f: &mut Formatter, items: &[T]) -> fmt::Result {
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            f.write_str(", ")?;
        }
        item.fmt(f)?;
    }
    Ok(())
}

impl Display for TypeParam {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self.variance {
            Variance::In => f.write_str("in ")?,
            Variance::Out => f.write_str("out ")?,
            _ => {}
        }
        f.write_str(&self.name)?;
        for (i, b) in self.bounds.iter().enumerate() {
            write!(f, "{}{b}", if i == 0 { " : " } else { " & " })?;
        }
        Ok(())
    }
}

/// `<T, R : Any> `, or nothing.
fn type_params(f: &mut Formatter, params: &[TypeParam], after: &str) -> fmt::Result {
    if params.is_empty() {
        return Ok(());
    }
    f.write_char('<')?;
    list(f, params)?;
    write!(f, ">{after}")
}

fn visibility(flags: u32) -> &'static str {
    match flags & (cf::PUBLIC | cf::PROTECTED | cf::INTERNAL | cf::PRIVATE | cf::PACKAGE_PRIVATE) {
        cf::PROTECTED => "protected ",
        cf::INTERNAL => "internal ",
        cf::PRIVATE => "private ",
        cf::PACKAGE_PRIVATE => "package-private ",
        _ => "",
    }
}

impl Display for Callable {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(visibility(self.flags))?;
        let words = [
            (cf::DEPRECATED, "@Deprecated "),
            (cf::STATIC, "static "),
            (cf::ABSTRACT, "abstract "),
            (cf::OPEN, "open "),
            (cf::CONST, "const "),
            (cf::LATEINIT, "lateinit "),
            (cf::SUSPEND, "suspend "),
            (cf::INLINE, "inline "),
            (cf::INFIX, "infix "),
            (cf::OPERATOR, "operator "),
        ];
        for (flag, word) in words {
            if self.flags & flag != 0 {
                f.write_str(word)?;
            }
        }
        match self.kind {
            CallableKind::Fun => f.write_str("fun ")?,
            CallableKind::Ctor => return write_params(f, "constructor", &self.params),
            CallableKind::Prop | CallableKind::JavaField => f.write_str(if self.flags & cf::VAR != 0 { "var " } else { "val " })?,
        }
        type_params(f, &self.type_params, " ")?;
        if let Some(r) = &self.receiver {
            // A function type as a receiver needs parentheses.
            match r {
                Ty::Class { fq, null: Null::NotNull, .. } if fq.contains("Function") => write!(f, "({r}).")?,
                _ => write!(f, "{r}.")?,
            }
        }
        if self.kind == CallableKind::Fun {
            write_params(f, &self.name, &self.params)?;
        } else {
            f.write_str(&self.name)?;
        }
        write!(f, ": {}", self.ret)
    }
}

fn write_params(f: &mut Formatter, name: &str, params: &[super::Param]) -> fmt::Result {
    write!(f, "{name}(")?;
    for (i, p) in params.iter().enumerate() {
        if i > 0 {
            f.write_str(", ")?;
        }
        if p.vararg {
            f.write_str("vararg ")?;
        }
        write!(f, "{}: {}", p.name, p.ty)?;
        if p.has_default {
            f.write_str(" = ...")?;
        }
    }
    f.write_char(')')
}

impl Display for Class {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(visibility(self.flags))?;
        let words = [
            (kf::DEPRECATED, "@Deprecated "),
            (kf::ABSTRACT, "abstract "),
            (kf::OPEN, "open "),
            (kf::SEALED, "sealed "),
            (kf::DATA, "data "),
            (kf::INNER, "inner "),
            (kf::VALUE, "value "),
            (kf::FUN_INTERFACE, "fun "),
        ];
        for (flag, word) in words {
            // Every interface is abstract; saying so is noise.
            if self.flags & flag != 0 && !(flag == kf::ABSTRACT && self.kind == ClassKind::Interface) {
                f.write_str(word)?;
            }
        }
        f.write_str(match self.kind {
            ClassKind::Class => "class ",
            ClassKind::Interface => "interface ",
            ClassKind::Object => "object ",
            ClassKind::CompanionObject => "companion object ",
            ClassKind::EnumClass => "enum class ",
            ClassKind::EnumEntry => "enum entry ",
            ClassKind::AnnotationClass => "annotation class ",
        })?;
        f.write_str(&self.fq)?;
        type_params(f, &self.type_params, "")?;
        if !self.supertypes.is_empty() {
            f.write_str(" : ")?;
            list(f, &self.supertypes)?;
        }
        writeln!(f, " {{  // {:?}", self.origin)?;
        if !self.enum_entries.is_empty() {
            writeln!(f, "    {}", self.enum_entries.join(", "))?;
        }
        for m in &self.members {
            writeln!(f, "    {m}")?;
        }
        for n in &self.nested {
            let companion = if self.companion.as_deref() == Some(&**n) { "companion " } else { "" };
            writeln!(f, "    {companion}class {n}")?;
        }
        f.write_char('}')
    }
}
