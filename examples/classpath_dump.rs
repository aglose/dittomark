//! Looks into a classpath the way `greenlight::classpath` reads it; for inspection and timing.
//!
//! ```text
//! cargo run --release --example classpath_dump -- <classpath-file> <command>
//! ```
//!
//! The classpath file has one archive per line (or several separated by `:`). Commands:
//!
//! - `class <fq>...`: the class as Kotlin would declare it;
//! - `callables <package> <name>`: the top-level functions and properties of that name;
//! - `alias <fq>`: a type alias and what it stands for;
//! - `bench`: time to open, first lookups, and decoding everything;
//! - `verify`: decode everything, checking each entry's checksum, and print what fails;
//! - `names`: every class file, as `archive<TAB>name`;
//! - `javap <fq>...`: the members of Java classes in Java's notation, and `raw <fq>...` their
//!   names and descriptors, both to compare with `javap -s -p`.

use greenlight::classpath::{callable_flags, Callable, CallableKind, Classpath, Null, Ty, TyArg, Variance};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (Some(file), Some(command)) = (args.first(), args.get(1)) else {
        eprintln!("usage: classpath_dump <classpath-file> class|callables|alias|bench|verify|names|javap|raw [args]");
        return ExitCode::from(2);
    };
    let text = match std::fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{file}: {e}");
            return ExitCode::from(2);
        }
    };
    let entries: Vec<PathBuf> =
        text.lines().flat_map(|l| l.split(':')).map(str::trim).filter(|p| !p.is_empty()).map(PathBuf::from).collect();
    let rest = &args[2..];
    match command.as_str() {
        "bench" => bench(&entries),
        "verify" => return verify(&entries),
        _ => {}
    }
    let cp = Classpath::open(&entries);
    match command.as_str() {
        "bench" => {}
        "class" => {
            for fq in rest {
                match cp.class(fq) {
                    Some(c) => println!("{c}"),
                    None => println!("{fq}: not found"),
                }
            }
        }
        "callables" => {
            let (Some(package), Some(name)) = (rest.first(), rest.get(1)) else {
                eprintln!("callables <package> <name>");
                return ExitCode::from(2);
            };
            for c in cp.callables(package, name).iter() {
                println!("{c}");
            }
        }
        "alias" => {
            for fq in rest {
                match cp.typealias_decl(fq) {
                    Some(a) => {
                        let params: Vec<String> = a.type_params.iter().map(|p| p.to_string()).collect();
                        let params = if params.is_empty() { String::new() } else { format!("<{}>", params.join(", ")) };
                        println!("typealias {}{params} = {}", a.fq, a.expansion)
                    }
                    None => println!("{fq}: not found"),
                }
            }
        }
        "names" => {
            for (archive, name) in cp.class_file_names() {
                println!("{}\t{name}", archive.display());
            }
        }
        "javap" => {
            for fq in rest {
                let Some(c) = cp.class(fq) else {
                    println!("== {fq} none");
                    continue;
                };
                println!("== {fq} {:?}", c.origin);
                for m in &c.members {
                    println!("{}", java_member(m));
                }
                for e in &c.enum_entries {
                    println!("static field {e} {}", c.fq);
                }
            }
        }
        "raw" => {
            for fq in rest {
                println!("== {fq}");
                for m in cp.raw_members(fq).unwrap_or_default().iter() {
                    println!("{} {} {}", if m.kept { 'K' } else { 'S' }, m.name, m.descriptor);
                }
            }
        }
        other => {
            eprintln!("unknown command {other}");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}

fn ms(from: Instant) -> f64 {
    from.elapsed().as_secs_f64() * 1e3
}

fn bench(entries: &[PathBuf]) {
    let start = Instant::now();
    let cp = Classpath::open(entries);
    println!("open: {:.2} ms for {} archives ({} listed)", ms(start), cp.stats().archives, entries.len());
    for fq in ["kotlin.String", "java.util.Locale", "android.content.Context"] {
        let start = Instant::now();
        let found = cp.class(fq);
        let first = ms(start);
        let start = Instant::now();
        let again = cp.class(fq);
        println!(
            "class {fq}: first {first:.3} ms, again {:.0} ns; {}",
            start.elapsed().as_nanos(),
            found.map_or("not found".to_string(), |c| format!("{} members", c.members.len()))
        );
        drop(again);
    }
    for (package, name) in [("kotlin.text", "format"), ("kotlin.collections", "map"), ("kotlin", "apply")] {
        let start = Instant::now();
        let found = cp.callables(package, name);
        let first = ms(start);
        let start = Instant::now();
        let again = cp.callables(package, name);
        println!("callables {package}.{name}: first {first:.3} ms, again {:.0} ns; {} found", start.elapsed().as_nanos(), found.len());
        drop(again);
    }
    let s = cp.stats();
    println!(
        "so far: {} classes, {} packages, {:.2} MB inflated, {:.2} ms decoding",
        s.classes,
        s.packages,
        s.bytes_inflated as f64 / 1e6,
        s.decode_nanos as f64 / 1e6
    );
    // What a lookup costs once the answer is known, and when there is none.
    let rounds = 1_000_000;
    let start = Instant::now();
    let mut found = 0;
    for _ in 0..rounds {
        found += cp.class("kotlin.String").is_some() as usize + cp.class("android.content.Context").is_some() as usize;
        found += cp.class("kotlin.text.NoSuchClass").is_some() as usize + cp.has_package("kotlin.nosuch") as usize;
        found += cp.callables("kotlin.text", "format").len() + cp.callables("kotlin.text", "noSuchFunction").len();
    }
    println!("known answers: {:.0} ns a lookup ({found} found)", start.elapsed().as_nanos() as f64 / (6 * rounds) as f64);
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    for threads in [1, cores] {
        // A fresh classpath each time, so that nothing is already known.
        let cp = Classpath::open(entries);
        let start = Instant::now();
        let t = cp.decode_everything(threads, false, &|_| {});
        let secs = start.elapsed().as_secs_f64();
        println!(
            "everything on {threads} thread(s): {:.0} ms; {} archives, {} class files ({} Java, {} Kotlin, {} facades, {} other), \
             {} builtin classes, {} module files, {} callables, {} type aliases, {} failures; {:.1} MB of class files, {:.0} MB/s",
            secs * 1e3,
            t.archives,
            t.class_files,
            t.java_classes,
            t.kotlin_classes,
            t.facades,
            t.other_class_files,
            t.builtin_classes,
            t.module_files,
            t.callables,
            t.type_aliases,
            t.failures,
            t.bytes as f64 / 1e6,
            t.bytes as f64 / 1e6 / secs
        );
    }
}

fn verify(entries: &[PathBuf]) -> ExitCode {
    let cp = Classpath::open(entries);
    let missing = entries.len() - cp.stats().archives;
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let t = cp.decode_everything(cores, true, &|f| {
        println!("{} {} {}: {}", if f.signature { "SIGNATURE" } else { "FAILED" }, f.archive.display(), f.entry, f.error)
    });
    println!("{t:#?}");
    println!("{missing} classpath entries could not be opened");
    if t.failures > 0 {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// A member of a Java class in the notation of `javap`: `method name(int, java.lang.String...) void`.
fn java_member(m: &Callable) -> String {
    let params = || {
        let list: Vec<String> = m.params.iter().map(|p| java_type(&p.ty, false) + if p.vararg { "..." } else { "" }).collect();
        list.join(", ")
    };
    let is_static = if m.flags & callable_flags::STATIC != 0 { "static " } else { "" };
    match m.kind {
        CallableKind::Ctor => format!("ctor ({})", params()),
        CallableKind::Fun => format!("{is_static}method {}({}) {}", m.name, params(), java_type(&m.ret, false)),
        _ => format!("{is_static}field {} {}", m.name, java_type(&m.ret, false)),
    }
}

/// The Java type a `Ty` read from a Java class came from. `boxed` is for a type argument, where
/// `kotlin.Int` can only have been `Integer`.
fn java_type(ty: &Ty, boxed: bool) -> String {
    let (fq, args, null) = match ty {
        Ty::Unknown => return "?".into(),
        Ty::Param { name, .. } => return name.to_string(),
        Ty::Class { fq, args, null, .. } => (&**fq, args, *null),
    };
    let arg = |a: &TyArg| match a.variance {
        Variance::Star => "?".to_string(),
        Variance::Out => format!("? extends {}", java_type(&a.ty, true)),
        Variance::In => format!("? super {}", java_type(&a.ty, true)),
        Variance::Inv => java_type(&a.ty, true),
    };
    if fq == "kotlin.Array" && args.len() == 1 {
        return java_type(&args[0].ty, false) + "[]";
    }
    let primitive = |name: &str| if boxed || null != Null::NotNull { None } else { Some(name.to_string()) };
    let java = match fq {
        "kotlin.Unit" if null == Null::NotNull => return "void".into(),
        "kotlin.Byte" => primitive("byte").unwrap_or("java.lang.Byte".into()),
        "kotlin.Short" => primitive("short").unwrap_or("java.lang.Short".into()),
        "kotlin.Int" => primitive("int").unwrap_or("java.lang.Integer".into()),
        "kotlin.Long" => primitive("long").unwrap_or("java.lang.Long".into()),
        "kotlin.Char" => primitive("char").unwrap_or("java.lang.Character".into()),
        "kotlin.Float" => primitive("float").unwrap_or("java.lang.Float".into()),
        "kotlin.Double" => primitive("double").unwrap_or("java.lang.Double".into()),
        "kotlin.Boolean" => primitive("boolean").unwrap_or("java.lang.Boolean".into()),
        "kotlin.ByteArray" => "byte[]".into(),
        "kotlin.ShortArray" => "short[]".into(),
        "kotlin.IntArray" => "int[]".into(),
        "kotlin.LongArray" => "long[]".into(),
        "kotlin.CharArray" => "char[]".into(),
        "kotlin.FloatArray" => "float[]".into(),
        "kotlin.DoubleArray" => "double[]".into(),
        "kotlin.BooleanArray" => "boolean[]".into(),
        "kotlin.Any" => "java.lang.Object".into(),
        "kotlin.String" => "java.lang.String".into(),
        "kotlin.CharSequence" => "java.lang.CharSequence".into(),
        "kotlin.Throwable" => "java.lang.Throwable".into(),
        "kotlin.Cloneable" => "java.lang.Cloneable".into(),
        "kotlin.Number" => "java.lang.Number".into(),
        "kotlin.Comparable" => "java.lang.Comparable".into(),
        "kotlin.Enum" => "java.lang.Enum".into(),
        "kotlin.Annotation" => "java.lang.annotation.Annotation".into(),
        "kotlin.collections.MutableIterable" => "java.lang.Iterable".into(),
        "kotlin.collections.MutableIterator" => "java.util.Iterator".into(),
        "kotlin.collections.MutableCollection" => "java.util.Collection".into(),
        "kotlin.collections.MutableList" => "java.util.List".into(),
        "kotlin.collections.MutableSet" => "java.util.Set".into(),
        "kotlin.collections.MutableListIterator" => "java.util.ListIterator".into(),
        "kotlin.collections.MutableMap" => "java.util.Map".into(),
        "kotlin.collections.MutableMap.MutableEntry" => "java.util.Map.Entry".into(),
        other => match other.strip_prefix("kotlin.Function") {
            Some(n) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => format!("kotlin.jvm.functions.Function{n}"),
            _ => other.to_string(),
        },
    };
    if args.is_empty() {
        return java;
    }
    let args: Vec<String> = args.iter().map(arg).collect();
    format!("{java}<{}>", args.join(", "))
}
