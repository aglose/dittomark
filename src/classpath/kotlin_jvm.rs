//! Which JVM method a Kotlin function, constructor or getter compiles to.
//!
//! The metadata says so in a thrifty way (`JvmProtoBufUtil.getJvmMethodSignature`): the method's
//! name if it is not the function's, and its descriptor if it is not the "trivial" one, which is
//! each parameter's and the result's class, mapped by name alone (`ClassMapperLite`), nullability
//! and type arguments ignored. So from a decoded `Callable` and that the method's name and
//! descriptor can be said, unless a type parameter is among its types.
//!
//! Two things use it. What Kotlin marks `@Deprecated` is known from the class file, where the
//! method has the `Deprecated` attribute; this finds the declaration the method belongs to. And it
//! is a check of the decoding: the method said must be in the class file, and if it is not, the
//! receiver, a parameter, the result or a name was decoded wrongly. `decode_everything` checks
//! every member of every Kotlin class and facade that way when asked to.

use super::kotlin_metadata::JvmSig;
use super::{Callable, CallableKind, Null, Ty};

/// A descriptor with `.` for both `/` and `$`: `Ty` does not say where a class's package ends.
pub(crate) fn normalized(desc: &str) -> String {
    desc.replace(['/', '$'], ".")
}

/// Appends the trivial descriptor of the class of `ty`, normalized; false if it is no class.
fn trivial(ty: &Ty, out: &mut String) -> bool {
    let Ty::Class { fq, .. } = ty else { return false };
    let primitives =
        [("Boolean", "Z"), ("Char", "C"), ("Byte", "B"), ("Short", "S"), ("Int", "I"), ("Float", "F"), ("Long", "J"), ("Double", "D")];
    let Some(name) = fq.strip_prefix("kotlin.") else {
        out.push_str(&format!("L{};", normalized(fq)));
        return true;
    };
    let digits = |n: &str, most: u32| n.parse::<u32>().ok().filter(|&i| i <= most && !n.starts_with('+'));
    for (kotlin, letter) in primitives {
        if let Some(rest) = name.strip_prefix(kotlin) {
            match rest {
                "" => out.push_str(letter),
                "Array" => out.push_str(&format!("[{letter}")),
                ".Companion" if kotlin != "Boolean" => out.push_str(&format!("Lkotlin.jvm.internal.{kotlin}CompanionObject;")),
                _ => continue,
            }
            return true;
        }
    }
    let java = match name {
        "Unit" => {
            out.push('V');
            return true;
        }
        "Any" => "java.lang.Object".to_string(),
        "Nothing" => "java.lang.Void".to_string(),
        "Annotation" => "java.lang.annotation.Annotation".to_string(),
        "String" | "CharSequence" | "Throwable" | "Cloneable" | "Number" | "Comparable" | "Enum" => format!("java.lang.{name}"),
        "String.Companion" | "Enum.Companion" => format!("kotlin.jvm.internal.{}CompanionObject", &name[..name.len() - 10]),
        "collections.Iterable" | "collections.MutableIterable" => "java.lang.Iterable".to_string(),
        "collections.Map.Entry" | "collections.MutableMap.MutableEntry" => "java.util.Map.Entry".to_string(),
        _ => {
            let collection = name.strip_prefix("collections.").map(|c| c.strip_prefix("Mutable").unwrap_or(c));
            if let Some(c @ ("Iterator" | "Collection" | "List" | "Set" | "Map" | "ListIterator")) = collection {
                format!("java.util.{c}")
            } else if let Some(n) = name.strip_prefix("Function").and_then(|n| digits(n, 22)) {
                format!("kotlin.jvm.functions.Function{n}")
            } else if name.strip_prefix("reflect.KFunction").and_then(|n| digits(n, 22)).is_some() {
                "kotlin.reflect.KFunction".to_string()
            } else if let Some(n) = name.strip_prefix("coroutines.SuspendFunction").and_then(|n| digits(n, 1000)) {
                // Written as the function type it compiles to: one more parameter.
                if n < 22 {
                    format!("kotlin.jvm.functions.Function{}", n + 1)
                } else {
                    format!("kotlin.Function{}", n + 1)
                }
            } else {
                normalized(fq)
            }
        }
    };
    out.push_str(&format!("L{java};"));
    true
}

/// The name and normalized descriptor of the JVM method `c` compiles to, given what its metadata
/// says of it; `None` when that cannot be said from here.
pub(crate) fn jvm_method(c: &Callable, sig: &JvmSig) -> Option<(String, String)> {
    let name = match (&sig.name, c.kind) {
        (Some(n), _) => n.to_string(),
        (None, CallableKind::Ctor) => "<init>".to_string(),
        (None, CallableKind::Fun) => c.name.to_string(),
        _ => return None,
    };
    if let Some(desc) = &sig.desc {
        return Some((name, normalized(desc)));
    }
    let mut desc = String::from("(");
    if let Some(r) = &c.receiver {
        trivial(r, &mut desc).then_some(())?;
    }
    for p in &c.params {
        if !p.vararg {
            trivial(&p.ty, &mut desc).then_some(())?;
            continue;
        }
        // The parameter's own type is the array: of a primitive, or `kotlin.Array`, whose
        // trivial descriptor is never the real one (so the metadata states the real one).
        let before = desc.len();
        trivial(&p.ty, &mut desc).then_some(())?;
        let primitive = desc.len() == before + 1 && matches!(p.ty, Ty::Class { null: Null::NotNull, .. });
        let element = desc.split_off(before);
        desc.push_str(&if primitive { format!("[{element}") } else { "Lkotlin.Array;".to_string() });
    }
    desc.push(')');
    if c.kind == CallableKind::Ctor {
        desc.push('V');
    } else {
        trivial(&c.ret, &mut desc).then_some(())?;
    }
    Some((name, desc))
}
