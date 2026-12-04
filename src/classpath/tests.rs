//! Tests of the readers on data made here, and of the whole on the jars of this machine: the
//! Kotlin standard library from the Gradle cache, an Android SDK's `android.jar`, a JDK's
//! `java.base.jmod`. A test whose jars are not there passes without checking anything.

use super::java_sig::{JavaNames, Sig};
use super::zip::{crc32, Store, Zip};
use super::*;
use std::path::{Path, PathBuf};

fn hex(s: &str) -> Vec<u8> {
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap()).collect()
}

/// 408 bytes of text, and their deflate as a dynamic block (zlib, level 9).
fn sample_text() -> Vec<u8> {
    let mut t = b"The quick brown fox jumps over the lazy dog. ".repeat(3);
    t.extend(b"Pack my box with five dozen liquor jugs; how vexingly quick daft zebras jump! 0123456789 ".repeat(2));
    t.extend(32u8..127);
    t
}

const SAMPLE_DEFLATED: &str = "b58d6952c2401805aff2a12082c8228a222eac02a2801a0454c00999240349864cf6009edd298b2a4fc0efeed74f5031980e\
992f4164d43340a63e2c1c7d65017531039b630d850148544983b037b98fb8a7072072c923b60a3271314721364023a64319df2a560954ea818b7d62285ab0cb4b48b6\
21c42243d6df4104b2b9b3fcf945e1f2aab8bf30440e0ea3b1a3f8712279923a4d67fed175e9e6f6eebe5ca9d6ea8d8766abfdd8797aeef6fa2faf6fc2e07d381a7f7c\
7e4da6b36f24ce252c2b2a592c35dda02b9359b6e37a7e10ae37db9f5f";

#[test]
fn inflate_blocks() {
    let inflate = |src: &[u8], len: usize| {
        let mut out = vec![0u8; len];
        super::inflate::inflate(src, &mut out).map(|n| out[..n].to_vec())
    };
    // A fixed block, a stored block, a dynamic block.
    assert_eq!(inflate(&hex("4b4c4a0600"), 3).unwrap(), b"abc");
    assert_eq!(inflate(&hex("010c00f3ff73746f726564206279746573"), 12).unwrap(), b"stored bytes");
    let text = sample_text();
    assert_eq!(inflate(&hex(SAMPLE_DEFLATED), text.len()).unwrap(), text);
    assert_eq!(crc32(&text), 2531089497);
    // Too little room, and input that stops short, are errors, not panics.
    assert!(inflate(&hex(SAMPLE_DEFLATED), text.len() - 1).is_err());
    let deflated = hex(SAMPLE_DEFLATED);
    for cut in 0..deflated.len() {
        assert!(inflate(&deflated[..cut], text.len()).is_err(), "cut at {cut}");
    }
    // Nor does garbage panic.
    for seed in 0..200u32 {
        let junk: Vec<u8> = (0..64u32).map(|i| (seed.wrapping_mul(2654435761).wrapping_add(i * 40503) >> 7) as u8).collect();
        let _ = inflate(&junk, 256);
    }
}

/// A zip of `files` (name, contents, and the deflated form if it is to be stored deflated), with
/// `prefix` before it as a jmod has its header.
fn zip_of(prefix: &[u8], files: &[(&str, &[u8], Option<&[u8]>)]) -> Vec<u8> {
    let mut out = prefix.to_vec();
    let mut directory = Vec::new();
    for (name, data, deflated) in files {
        let stored = deflated.unwrap_or(data);
        let offset = (out.len() - prefix.len()) as u32;
        let mut common = Vec::new();
        common.extend(20u16.to_le_bytes());
        common.extend(0u16.to_le_bytes());
        common.extend(if deflated.is_some() { 8u16 } else { 0u16 }.to_le_bytes());
        common.extend([0u8; 4]);
        common.extend(crc32(data).to_le_bytes());
        common.extend((stored.len() as u32).to_le_bytes());
        common.extend((data.len() as u32).to_le_bytes());
        common.extend((name.len() as u16).to_le_bytes());
        out.extend(b"PK\x03\x04");
        out.extend(&common);
        // A local extra field the directory does not mention.
        out.extend(4u16.to_le_bytes());
        out.extend(name.as_bytes());
        out.extend([0xca, 0xfe, 0, 0]);
        out.extend(stored.iter());
        directory.extend(b"PK\x01\x02");
        directory.extend(20u16.to_le_bytes());
        directory.extend(&common);
        directory.extend([0u8; 12]);
        directory.extend(offset.to_le_bytes());
        directory.extend(name.as_bytes());
    }
    let at = (out.len() - prefix.len()) as u32;
    out.extend(&directory);
    out.extend(b"PK\x05\x06");
    out.extend([0u8; 4]);
    out.extend((files.len() as u16).to_le_bytes());
    out.extend((files.len() as u16).to_le_bytes());
    out.extend((directory.len() as u32).to_le_bytes());
    out.extend(at.to_le_bytes());
    out.extend(0u16.to_le_bytes());
    out
}

#[test]
fn zip_entries() {
    let text = sample_text();
    let deflated = hex(SAMPLE_DEFLATED);
    let files: [(&str, &[u8], Option<&[u8]>); 2] = [("a/Plain.class", b"plain", None), ("a/b/Text.class", &text, Some(&deflated))];
    for prefix in [&b""[..], b"JM\x01\x00"] {
        let zip = Zip::open(Store::Mem(zip_of(prefix, &files))).unwrap();
        let entries: Vec<(u32, Vec<u8>)> = zip.entries().map(|(at, name)| (at, name.to_vec())).collect();
        assert_eq!(entries.iter().map(|(_, n)| &n[..]).collect::<Vec<_>>(), [&b"a/Plain.class"[..], b"a/b/Text.class"]);
        let mut inflated = 0;
        assert_eq!(zip.read(entries[0].0, &mut inflated).unwrap(), b"plain");
        assert_eq!(zip.read(entries[1].0, &mut inflated).unwrap(), text);
        assert_eq!(inflated, text.len() as u64);
        assert_eq!(zip.entry(entries[1].0).crc, crc32(&text));
    }
    assert!(Zip::open(Store::Mem(b"not a zip at all, but long enough to hold an end record".to_vec())).is_err());
    assert!(Zip::open(Store::Mem(Vec::new())).is_err());
}

#[test]
fn bit_encoding() {
    use super::kotlin_metadata::decode_bits;
    let data: Vec<u8> = (0..=255u8).chain([0, 0, 127, 128, 255]).collect();
    // Since 1.4: a zero character, then a character per byte, in modified UTF-8.
    let mut utf8 = vec![0xc0, 0x80];
    for &b in &data {
        match b {
            0 => utf8.extend([0xc0, 0x80]),
            1..=127 => utf8.push(b),
            _ => utf8.extend([0xc0 | b >> 6, 0x80 | b & 0x3f]),
        }
    }
    let (first, second) = utf8.split_at(100);
    assert_eq!(decode_bits(&[first, second]).unwrap(), data);
    // Before: seven bits a character, each plus one (so 0x7f is the zero, as two bytes).
    let mut bits = Vec::new();
    for &b in &data {
        bits.extend((0..8).map(|i| b >> i & 1));
    }
    let seven: Vec<u8> = bits.chunks(7).map(|c| c.iter().enumerate().fold(0, |v, (i, bit)| v | bit << i)).collect();
    let mut packed = Vec::new();
    for b in seven {
        match (b + 1) & 0x7f {
            0 => packed.extend([0xc0, 0x80]),
            c => packed.push(c),
        }
    }
    assert_eq!(decode_bits(&[&packed]).unwrap(), data);
    // The same with the marker some compilers put first: U+FFFF.
    let marked = [&[0xef, 0xbf, 0xbf][..], &packed].concat();
    assert_eq!(decode_bits(&[&marked]).unwrap(), data);
}

#[test]
fn java_signatures() {
    let names = JavaNames { inner: &[], exists: &|name| name == b"a/Outer" };
    let ty = |s: &str| Sig::new(s.as_bytes(), &names).ty().unwrap().to_string();
    assert_eq!(ty("I"), "kotlin.Int");
    assert_eq!(ty("V"), "kotlin.Unit");
    assert_eq!(ty("[J"), "kotlin.LongArray!");
    assert_eq!(ty("[[Ljava/lang/String;"), "kotlin.Array<kotlin.Array<kotlin.String!>!>!");
    assert_eq!(ty("Ljava/lang/Integer;"), "kotlin.Int!");
    assert_eq!(ty("Ljava/util/Map<TK;+Ljava/util/List<*>;>;"), "kotlin.collections.MutableMap<K!, out kotlin.collections.MutableList<*>!>!");
    assert_eq!(ty("Ljava/util/Map$Entry<-TK;[B>;"), "kotlin.collections.MutableMap.MutableEntry<in K!, kotlin.ByteArray!>!");
    assert_eq!(ty("Lkotlin/jvm/functions/Function1<TA;TB;>;"), "((A!) -> B!)!");
    assert_eq!(ty("Lkotlin/jvm/functions/FunctionN<TR;>;"), "kotlin.jvm.functions.FunctionN<R!>!");
    // A nested class is known by the class around it being there; `$` alone says nothing.
    assert_eq!(ty("La/Outer$In;"), "a.Outer.In!");
    assert_eq!(ty("La/Other$In;"), "a.Other$In!");
    assert_eq!(ty("La/Outer<TA;>.In<TB;>;"), "a.Outer.In<B!, A!>!");
    let (params, supers) = Sig::new(b"<T:Ljava/lang/Object;U::Ljava/lang/Comparable<TU;>;:Ljava/io/Closeable;>Ljava/lang/Object;Ljava/util/List<TT;>;", &names)
        .class_sig()
        .unwrap();
    assert_eq!(params.iter().map(|p| p.to_string()).collect::<Vec<_>>(), ["T", "U : kotlin.Comparable<U!>! & java.io.Closeable!"]);
    assert_eq!(supers.iter().map(|t| t.to_string()).collect::<Vec<_>>(), ["kotlin.Any!", "kotlin.collections.MutableList<T!>!"]);
    let (params, values, ret) = Sig::new(b"<T:Ljava/lang/Object;>(I[TT;Ljava/lang/String;)TT;^Ljava/io/IOException;", &names).method_sig().unwrap();
    assert_eq!((params.len(), values.len(), ret.to_string()), (1, 3, "T!".to_string()));
    for bad in ["", "L", "Ljava/lang/String", "Q", "[", "Ljava/util/List<", "(I", "<T:"] {
        assert!(Sig::new(bad.as_bytes(), &names).method_sig().is_err(), "{bad}");
    }
}

/// The components of a version, if it is a plain release (`2.1.20`, not `2.2.0-RC`).
fn version(name: &str) -> Option<Vec<u32>> {
    name.split('.').map(|part| part.parse().ok()).collect()
}

/// The newest jar of an artifact in the Gradle cache: `<group>/<artifact>/<version>/<hash>/<artifact>-<version>.<ext>`.
fn gradle_artifact(group: &str, artifact: &str, ext: &str) -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    let dir = Path::new(&home).join(".gradle/caches/modules-2/files-2.1").join(group).join(artifact);
    let mut versions: Vec<(Vec<u32>, PathBuf)> = Vec::new();
    for v in std::fs::read_dir(dir).ok()?.flatten() {
        let name = v.file_name().to_string_lossy().into_owned();
        let Some(parsed) = version(&name) else { continue };
        let file = format!("{artifact}-{name}.{ext}");
        let found = std::fs::read_dir(v.path()).ok()?.flatten().map(|hash| hash.path().join(&file)).find(|p| p.exists());
        versions.extend(found.map(|p| (parsed, p)));
    }
    versions.sort();
    versions.pop().map(|(_, p)| p)
}

fn stdlib() -> Option<PathBuf> {
    gradle_artifact("org.jetbrains.kotlin", "kotlin-stdlib", "jar")
}

/// `android.jar` of the newest installed platform.
fn android_jar() -> Option<PathBuf> {
    let sdk = match std::env::var_os("ANDROID_HOME") {
        Some(home) => PathBuf::from(home),
        None => Path::new(&std::env::var_os("HOME")?).join("Library/Android/sdk"),
    };
    let mut platforms: Vec<(Vec<u32>, PathBuf)> = Vec::new();
    for p in std::fs::read_dir(sdk.join("platforms")).ok()?.flatten() {
        let name = p.file_name().to_string_lossy().into_owned();
        let jar = p.path().join("android.jar");
        if let Some(v) = name.strip_prefix("android-").and_then(version).filter(|_| jar.exists()) {
            platforms.push((v, jar));
        }
    }
    platforms.sort();
    platforms.pop().map(|(_, p)| p)
}

fn java_base() -> Option<PathBuf> {
    let mut homes: Vec<PathBuf> = std::env::var_os("JAVA_HOME").map(PathBuf::from).into_iter().collect();
    if let Ok(jvms) = std::fs::read_dir("/Library/Java/JavaVirtualMachines") {
        homes.extend(jvms.flatten().map(|j| j.path().join("Contents/Home")));
    }
    homes.into_iter().map(|h| h.join("jmods/java.base.jmod")).find(|p| p.exists())
}

fn shown(callables: &[Callable]) -> Vec<String> {
    let mut out: Vec<String> = callables.iter().map(|c| c.to_string()).collect();
    out.sort();
    out
}

fn class_ty(fq: &str, null: Null) -> Ty {
    Ty::Class { fq: fq.into(), args: Vec::new(), null, ext_fn: false, suspend_fn: false }
}

#[test]
fn stdlib_top_level() {
    let Some(stdlib) = stdlib() else { return };
    let cp = Classpath::open(&[stdlib, PathBuf::from("/no/such.jar")]);
    assert_eq!(cp.stats().archives, 1);

    // The four `format`: on a String and on String.Companion, each with and without a Locale.
    let format = cp.callables("kotlin.text", "format");
    assert_eq!(
        shown(&format),
        [
            "inline fun kotlin.String.Companion.format(format: kotlin.String, vararg args: kotlin.Any?): kotlin.String",
            "inline fun kotlin.String.Companion.format(locale: java.util.Locale?, format: kotlin.String, vararg args: kotlin.Any?): kotlin.String",
            "inline fun kotlin.String.format(locale: java.util.Locale?, vararg args: kotlin.Any?): kotlin.String",
            "inline fun kotlin.String.format(vararg args: kotlin.Any?): kotlin.String",
        ]
    );
    let string = class_ty("kotlin.String", Null::NotNull);
    let plain = format.iter().find(|c| c.params.len() == 1 && c.receiver.as_ref() == Some(&string)).unwrap();
    assert_eq!(plain.kind, CallableKind::Fun);
    assert_eq!(plain.params[0], Param { name: "args".into(), ty: class_ty("kotlin.Any", Null::Nullable), has_default: false, vararg: true });
    assert_eq!(plain.ret, string);
    assert_ne!(plain.flags & callable_flags::PUBLIC, 0);
    assert_ne!(plain.flags & callable_flags::INLINE, 0);
    let on_companion = format.iter().find(|c| c.params.len() == 3).unwrap();
    assert_eq!(on_companion.receiver, Some(class_ty("kotlin.String.Companion", Null::NotNull)));
    assert_eq!(on_companion.params[0].ty, class_ty("java.util.Locale", Null::Nullable));
    assert_eq!(on_companion.params[1].ty, string);
    assert!(!on_companion.params[1].vararg && on_companion.params[2].vararg);

    // `apply`'s block is `T.() -> Unit`: a function type whose first argument is its receiver.
    let apply = cp.callables("kotlin", "apply");
    assert_eq!(shown(&apply), ["inline fun <T> T.apply(block: T.() -> kotlin.Unit): T"]);
    let t = Ty::Param { name: "T".into(), null: Null::NotNull };
    let arg = |ty: Ty| TyArg { variance: Variance::Inv, ty };
    let block = Ty::Class {
        fq: "kotlin.Function1".into(),
        args: vec![arg(t.clone()), arg(class_ty("kotlin.Unit", Null::NotNull))],
        null: Null::NotNull,
        ext_fn: true,
        suspend_fn: false,
    };
    assert_eq!(apply[0].params[0].ty, block);
    assert_eq!(apply[0].receiver, Some(t.clone()));
    assert_eq!(apply[0].type_params, [TypeParam { name: "T".into(), bounds: Vec::new(), variance: Variance::Inv }]);

    // `forEach` on an Iterable takes `(T) -> Unit`: no receiver in the function type.
    let for_each = cp.callables("kotlin.collections", "forEach");
    let on_iterable = for_each
        .iter()
        .find(|c| matches!(&c.receiver, Some(Ty::Class { fq, .. }) if &**fq == "kotlin.collections.Iterable"))
        .unwrap();
    assert_eq!(on_iterable.to_string(), "inline fun <T> kotlin.collections.Iterable<T>.forEach(action: (T) -> kotlin.Unit): kotlin.Unit");
    assert!(matches!(&on_iterable.params[0].ty, Ty::Class { fq, ext_fn: false, suspend_fn: false, .. } if &**fq == "kotlin.Function1"));

    // Defaults, type parameter bounds, properties, builtins' own functions, moved facades.
    let join = cp.callables("kotlin.collections", "joinToString");
    assert!(join.iter().all(|c| c.params.len() == 6 && c.params.iter().all(|p| p.has_default)));
    assert_eq!(shown(&cp.callables("kotlin", "arrayOf")), ["inline fun <T> arrayOf(vararg elements: T): kotlin.Array<T>"]);
    assert!(shown(&cp.callables("kotlin.collections", "lastIndex")).contains(&"val <T> kotlin.collections.List<T>.lastIndex: kotlin.Int".to_string()));
    assert!(shown(&cp.callables("kotlin.collections", "sorted"))
        .contains(&"fun <T : kotlin.Comparable<T>> kotlin.collections.Iterable<T>.sorted(): kotlin.collections.List<T>".to_string()));
    // `AutoCloseable.use` is declared in package kotlin by a class in kotlin/jdk7.
    assert!(cp.callables("kotlin", "use").iter().any(|c| c.receiver.is_some()));

    // Nothing of that name, no such package, a type alias.
    assert!(cp.callables("kotlin.text", "noSuchFunction").is_empty());
    assert!(cp.callables("no.such.pkg", "format").is_empty());
    assert!(cp.has_package("kotlin.text") && cp.has_package("kotlin") && !cp.has_package("kotlin.tex") && !cp.has_package("no.such"));
    assert_eq!(cp.typealias("kotlin.collections.ArrayList").unwrap().to_string(), "java.util.ArrayList<E>");
    assert_eq!(cp.typealias_decl("kotlin.collections.HashMap").unwrap().type_params.len(), 2);
    assert_eq!(cp.typealias("kotlin.Exception"), Some(class_ty("java.lang.Exception", Null::NotNull)));
    assert_eq!(cp.typealias("kotlin.String"), None);
    assert!(cp.has_classifier("kotlin", "String") && cp.has_classifier("kotlin", "Pair") && cp.has_classifier("kotlin", "Exception"));
    assert!(cp.has_classifier("kotlin.collections", "List") && cp.has_classifier("kotlin.collections", "ArrayList"));
    assert!(!cp.has_classifier("kotlin", "apply") && !cp.has_classifier("kotlin.collections", "Lisp"));
    assert_eq!(cp.failures(), 0);
}

#[test]
fn stdlib_classes() {
    let Some(stdlib) = stdlib() else { return };
    let cp = Classpath::open(&[stdlib]);

    // Builtins: no class file has them.
    let string = cp.class("kotlin.String").unwrap();
    assert_eq!((string.kind, string.origin), (ClassKind::Class, Origin::Builtin));
    let members = shown(&string.members);
    for expected in [
        "open val length: kotlin.Int",
        "operator fun plus(other: kotlin.Any?): kotlin.String",
        "open operator fun get(index: kotlin.Int): kotlin.Char",
        "open fun subSequence(startIndex: kotlin.Int, endIndex: kotlin.Int): kotlin.CharSequence",
        "open operator fun compareTo(other: kotlin.String): kotlin.Int",
    ] {
        assert!(members.contains(&expected.to_string()), "{expected} not in {members:?}");
    }
    assert_eq!(string.companion.as_deref(), Some("Companion"));
    assert_eq!(string.supertypes.iter().map(|t| t.to_string()).collect::<Vec<_>>(), ["kotlin.Comparable<kotlin.String>", "kotlin.CharSequence"]);
    assert_eq!(cp.class("kotlin.String.Companion").unwrap().kind, ClassKind::CompanionObject);

    let list = cp.class("kotlin.collections.List").unwrap();
    assert_eq!(list.kind, ClassKind::Interface);
    assert_eq!(list.type_params, [TypeParam { name: "E".into(), bounds: Vec::new(), variance: Variance::Out }]);
    assert_eq!(list.supertypes.iter().map(|t| t.to_string()).collect::<Vec<_>>(), ["kotlin.collections.Collection<E>"]);
    let entry = cp.class("kotlin.collections.Map.Entry").unwrap();
    assert_eq!((entry.origin, entry.kind, entry.type_params.len()), (Origin::Builtin, ClassKind::Interface, 2));
    assert_eq!(shown(&entry.members), ["abstract val key: K", "abstract val value: V"]);
    assert!(cp.class("kotlin.collections.MutableMap.MutableEntry").is_some());
    let int = cp.class("kotlin.Int").unwrap();
    assert!(shown(&int.members).contains(&"operator fun plus(other: kotlin.Long): kotlin.Long".to_string()));
    assert_eq!(cp.class("kotlin.Any").unwrap().supertypes, []);

    // Function types' classes exist in no file at all.
    let f2 = cp.class("kotlin.Function2").unwrap();
    assert_eq!(shown(&f2.members), ["abstract operator fun invoke(p1: P1, p2: P2): R"]);
    assert_eq!(f2.type_params.len(), 3);
    assert!(cp.class("kotlin.coroutines.SuspendFunction0").is_some() && cp.class("kotlin.Function").is_some());
    assert!(cp.class("kotlin.Function01").is_none() && cp.class("kotlin.Functions").is_none());

    // Classes from class files, by their metadata.
    let pair = cp.class("kotlin.Pair").unwrap();
    assert_eq!((pair.origin, pair.kind), (Origin::Kotlin, ClassKind::Class));
    assert_ne!(pair.flags & class_flags::DATA, 0);
    assert!(shown(&pair.members).contains(&"fun copy(first: A = ..., second: B = ...): kotlin.Pair<A, B>".to_string()));
    assert!(shown(&pair.members).contains(&"constructor(first: A, second: B)".to_string()));
    let mode = cp.class("kotlin.LazyThreadSafetyMode").unwrap();
    assert_eq!(mode.kind, ClassKind::EnumClass);
    assert_eq!(mode.enum_entries.iter().map(|e| &**e).collect::<Vec<_>>(), ["SYNCHRONIZED", "PUBLICATION", "NONE"]);
    let sequence_scope = cp.class("kotlin.sequences.SequenceScope").unwrap();
    assert!(shown(&sequence_scope.members).contains(&"abstract suspend fun yield(value: T): kotlin.Unit".to_string()));
    assert_ne!(sequence_scope.flags & class_flags::ABSTRACT, 0);
    let companion = cp.class("kotlin.collections.AbstractList.Companion").unwrap();
    assert_eq!(companion.kind, ClassKind::CompanionObject);
    assert_ne!(companion.flags & class_flags::INTERNAL, 0);
    let regex = cp.class("kotlin.text.Regex").unwrap();
    assert_eq!(regex.companion.as_deref(), Some("Companion"));
    assert!(regex.nested.iter().any(|n| &**n == "Companion"));
    assert!(shown(&regex.members).iter().any(|m| m.starts_with("infix fun matches(")));
    let result = cp.class("kotlin.Result").unwrap();
    assert_ne!(result.flags & class_flags::VALUE, 0);

    // Not classes Kotlin code can name: a facade, a name that is no class, a package.
    assert!(cp.class("kotlin.text.StringsKt").is_none());
    assert!(cp.class("kotlin.text.StringsKt__StringsJVMKt").is_none());
    assert!(cp.class("kotlin.NoSuchClass").is_none() && cp.class("kotlin.text").is_none() && cp.class("").is_none());
    // Asked again, the same object.
    assert!(Arc::ptr_eq(&cp.class("kotlin.Pair").unwrap(), &pair));
    assert_eq!(cp.failures(), 0);
}

#[test]
fn java_classes() {
    let Some(jmod) = java_base() else { return };
    let cp = Classpath::open(&[jmod]);
    let locale = cp.class("java.util.Locale").unwrap();
    assert_eq!((locale.origin, locale.kind), (Origin::Java, ClassKind::Class));
    let root = locale.members.iter().find(|m| &*m.name == "ROOT").unwrap();
    assert_eq!(root.kind, CallableKind::JavaField);
    assert_eq!(root.ret, class_ty("java.util.Locale", Null::Platform));
    assert_eq!(root.flags & (callable_flags::STATIC | callable_flags::PUBLIC | callable_flags::VAR), callable_flags::STATIC | callable_flags::PUBLIC);
    assert!(locale.nested.iter().any(|n| &**n == "Builder"));
    let members = shown(&locale.members);
    assert!(members.contains(&"static fun forLanguageTag(p0: kotlin.String!): java.util.Locale!".to_string()), "{members:?}");
    assert!(members.contains(&"constructor(p0: kotlin.String!, p1: kotlin.String!)".to_string())
        || members.contains(&"@Deprecated constructor(p0: kotlin.String!, p1: kotlin.String!)".to_string()));
    assert_eq!(locale.supertypes.iter().map(|t| t.to_string()).collect::<Vec<_>>(), ["kotlin.Any", "kotlin.Cloneable", "java.io.Serializable"]);

    // Nested classes, by Kotlin's name and by the file's.
    let entry = cp.class("java.util.Map.Entry").unwrap();
    assert_eq!((&*entry.fq, entry.kind), ("java.util.Map.Entry", ClassKind::Interface));
    assert_eq!(entry.type_params.iter().map(|p| &*p.name).collect::<Vec<_>>(), ["K", "V"]);
    assert!(shown(&entry.members).contains(&"abstract fun getKey(): K!".to_string()));
    assert_eq!(cp.class("java.util.Map$Entry").unwrap().fq, entry.fq);
    let category = cp.class("java.util.Locale.Category").unwrap();
    assert_eq!(category.kind, ClassKind::EnumClass);
    assert_eq!(category.enum_entries.iter().map(|e| &**e).collect::<Vec<_>>(), ["DISPLAY", "FORMAT"]);
    assert!(shown(&category.members).contains(&"static fun valueOf(p0: kotlin.String!): java.util.Locale.Category!".to_string()));

    // Generics, arrays, varargs, mapped types.
    let list = cp.class("java.util.List").unwrap();
    let members = shown(&list.members);
    for expected in [
        "abstract fun <T> toArray(p0: kotlin.Array<T!>!): kotlin.Array<T!>!",
        "abstract fun addAll(p0: kotlin.collections.MutableCollection<out E!>!): kotlin.Boolean",
        "static fun <E> of(vararg p0: E!): kotlin.collections.MutableList<E!>!",
        "abstract fun get(p0: kotlin.Int): E!",
        "open fun sort(p0: java.util.Comparator<in E!>!): kotlin.Unit",
    ] {
        assert!(members.contains(&expected.to_string()), "{expected} not in {members:?}");
    }
    assert_eq!(list.supertypes.iter().map(|t| t.to_string()).collect::<Vec<_>>(), ["kotlin.collections.MutableCollection<E!>"]);
    let string = cp.class("java.lang.String").unwrap();
    assert!(shown(&string.members).contains(&"static fun format(p0: kotlin.String!, vararg p1: kotlin.Any!): kotlin.String!".to_string()));
    assert!(shown(&string.members).contains(&"open fun toCharArray(): kotlin.CharArray!".to_string()));
    assert!(string.supertypes.iter().any(|t| t.to_string() == "kotlin.Comparable<kotlin.String!>"));
    // An inner class's constructor does not take its outer instance; `Thread.State` has none.
    let itr = cp.class("java.util.AbstractList.Itr").unwrap();
    assert_ne!(itr.flags & class_flags::INNER, 0);
    assert!(shown(&itr.members).iter().any(|m| m.ends_with("constructor()")), "{:?}", shown(&itr.members));
    assert!(cp.class("java.lang.Deprecated").is_some_and(|c| c.kind == ClassKind::AnnotationClass));
    let thread = cp.class("java.lang.Thread").unwrap();
    assert!(thread.members.iter().any(|m| &*m.name == "stop" && m.flags & callable_flags::DEPRECATED != 0));
    assert!(cp.has_package("java.util") && cp.has_package("java") && cp.has_classifier("java.util", "Locale"));
    assert!(!cp.has_classifier("java.util", "Map.Entry") && !cp.has_package("classes.java.util"));
    assert_eq!(cp.failures(), 0);
}

#[test]
fn android_classes() {
    let Some(android) = android_jar() else { return };
    let cp = Classpath::open(&[android]);
    let context = cp.class("android.content.Context").unwrap();
    assert_ne!(context.flags & class_flags::ABSTRACT, 0);
    // `getString(int)`: an Int in, a String out; annotated `@NonNull` in recent SDKs.
    let get_string = context.members.iter().find(|m| &*m.name == "getString" && m.params.len() == 1).unwrap();
    assert_eq!(get_string.params[0].ty, class_ty("kotlin.Int", Null::NotNull));
    assert!(matches!(&get_string.ret, Ty::Class { fq, null: Null::NotNull | Null::Platform, .. } if &**fq == "kotlin.String"));
    let formatted = context.members.iter().find(|m| &*m.name == "getString" && m.params.len() == 2).unwrap();
    assert!(formatted.params[1].vararg);
    assert!(matches!(&formatted.params[1].ty, Ty::Class { fq, .. } if &**fq == "kotlin.Any"));
    // Nullability annotations of the SDK are read: `getSystemServiceName` may return null.
    let name = context.members.iter().find(|m| &*m.name == "getSystemServiceName").unwrap();
    assert!(matches!(&name.ret, Ty::Class { null: Null::Nullable | Null::Platform, .. }));
    let view = cp.class("android.view.View").unwrap();
    assert!(view.nested.iter().any(|n| &**n == "OnClickListener"));
    assert_eq!(cp.class("android.view.View.OnClickListener").unwrap().kind, ClassKind::Interface);
    assert_eq!(cp.failures(), 0);
}

#[test]
fn coroutines() {
    let (Some(stdlib), Some(coroutines)) = (stdlib(), gradle_artifact("org.jetbrains.kotlinx", "kotlinx-coroutines-core-jvm", "jar")) else {
        return;
    };
    let cp = Classpath::open(&[stdlib, coroutines]);
    let launch = cp.callables("kotlinx.coroutines", "launch");
    let scope = class_ty("kotlinx.coroutines.CoroutineScope", Null::NotNull);
    let on_scope = launch.iter().find(|c| c.receiver.as_ref() == Some(&scope) && c.params.iter().any(|p| &*p.name == "context")).unwrap();
    // `block: suspend CoroutineScope.() -> Unit`.
    let block = on_scope.params.iter().find(|p| &*p.name == "block").unwrap();
    assert_eq!(block.ty.to_string(), "suspend kotlinx.coroutines.CoroutineScope.() -> kotlin.Unit");
    let arg = |ty: Ty| TyArg { variance: Variance::Inv, ty };
    let expected = Ty::Class {
        fq: "kotlin.coroutines.SuspendFunction1".into(),
        args: vec![arg(scope.clone()), arg(class_ty("kotlin.Unit", Null::NotNull))],
        null: Null::NotNull,
        ext_fn: true,
        suspend_fn: true,
    };
    assert_eq!(block.ty, expected);
    assert!(on_scope.params.iter().filter(|p| p.has_default).count() >= 2);
    assert_eq!(on_scope.ret, class_ty("kotlinx.coroutines.Job", Null::NotNull));
    let with_context = cp.callables("kotlinx.coroutines", "withContext");
    assert!(with_context.iter().all(|c| c.flags & callable_flags::SUSPEND != 0) && !with_context.is_empty());
    let job = cp.class("kotlinx.coroutines.Job").unwrap();
    assert_eq!(job.companion.as_deref(), Some("Key"));
    assert!(shown(&job.members).contains(&"abstract suspend fun join(): kotlin.Unit".to_string()));
    assert_eq!(cp.failures(), 0);
}

/// Class files and metadata cut short or with bytes changed are errors (or decode to something
/// else), never panics: a jar may be damaged, and nothing here trusts a length it reads.
#[test]
fn damaged_input() {
    let Some(stdlib) = stdlib() else { return };
    let cp = Classpath::open(&[stdlib]);
    let mut next = 12345u32;
    let mut random = move || {
        next = next.wrapping_mul(1664525).wrapping_add(1013904223);
        next >> 8
    };
    for name in ["kotlin/Pair", "kotlin/text/StringsKt__StringsJVMKt", "kotlin/collections/AbstractList", "kotlin/text/Regex$Companion"] {
        let (archive, at) = cp.find(name.as_bytes()).unwrap();
        let bytes = cp.read(archive, at).unwrap();
        assert!(cp.decode(&bytes).is_ok());
        for _ in 0..300 {
            let cut = random() as usize % bytes.len();
            let _ = cp.decode(&bytes[..cut]);
            let mut changed = bytes.clone();
            for _ in 0..1 + random() % 4 {
                let i = random() as usize % changed.len();
                changed[i] = random() as u8;
            }
            if let Ok(Decoded::Facade(part)) = cp.decode(&changed) {
                for d in part.decls().unwrap_or_default() {
                    let _ = part.callable(&d);
                }
            }
        }
    }
    // The same for a builtins file and a module file.
    for name in ["kotlin/kotlin.kotlin_builtins", "META-INF/kotlin-stdlib.kotlin_module"] {
        let archive = &cp.main.archives[0];
        let Some((at, _)) = archive.zip.entries().find(|(_, n)| *n == name.as_bytes()) else { continue };
        let bytes = cp.read(archive, at).unwrap();
        for _ in 0..200 {
            let mut changed = bytes.clone();
            changed.truncate(1 + random() as usize % bytes.len());
            let i = random() as usize % changed.len();
            changed[i] = random() as u8;
            let _ = super::kotlin_metadata::parse_module(&changed);
            if let Ok(part) = Part::from_builtins(changed) {
                for d in part.decls().unwrap_or_default() {
                    let _ = part.callable(&d);
                }
                for (_, range) in &part.classes {
                    let _ = part.class(*range, &|_| None);
                }
            }
        }
    }
}

#[test]
fn shared_between_threads() {
    fn shared<T: Send + Sync>() {}
    shared::<Classpath>();
    shared::<Arc<Class>>();
}

#[test]
fn aar() {
    // Any aar will do: its classes are in the `classes.jar` inside it.
    let found = ["androidx.activity/activity", "androidx.core/core", "androidx.fragment/fragment", "androidx.lifecycle/lifecycle-runtime"]
        .iter()
        .find_map(|ga| ga.split_once('/').and_then(|(group, artifact)| gradle_artifact(group, artifact, "aar")));
    let Some(aar) = found else { return };
    let cp = Classpath::open(&[aar.clone()]);
    assert_eq!(cp.stats().archives, 1);
    let names = cp.class_file_names();
    assert!(!names.is_empty(), "{} has no classes", aar.display());
    let decoded = names.iter().filter(|(_, name)| cp.class(name).is_some()).count();
    assert!(decoded > 0);
    let package = names[0].1.rsplit_once('.').map_or("", |(p, _)| p);
    assert!(cp.has_package(package));
    let totals = cp.decode_everything(2, true, &|f| assert!(f.signature, "{}: {}", f.entry, f.error));
    assert_eq!((totals.failures, totals.class_files), (0, names.len() as u64));
}

#[test]
fn everything_decodes_on_many_threads() {
    let Some(stdlib) = stdlib() else { return };
    let entries: Vec<PathBuf> = [Some(stdlib), android_jar(), java_base()].into_iter().flatten().collect();
    let cp = Classpath::open(&entries);
    let totals = cp.decode_everything(4, true, &|f| panic!("{} {}: {}", f.archive.display(), f.entry, f.error));
    assert_eq!((totals.failures, totals.signature_mismatches), (0, 0));
    assert!(totals.signatures_checked > 5000);
    assert!(totals.kotlin_classes > 300 && totals.facades > 50 && totals.builtin_classes > 50 && totals.module_files >= 1);
    assert_eq!(totals.unlisted_facades, 0);

    // Many threads asking for the same things get the same answers.
    let names = ["kotlin.String", "kotlin.collections.List", "kotlin.Pair", "kotlin.text.Regex", "java.util.Locale", "kotlin.NoSuch"];
    let alone: Vec<Option<Arc<Class>>> = names.iter().map(|n| Classpath::open(&entries).class(n)).collect();
    let fresh = Classpath::open(&entries);
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                for (name, expected) in names.iter().zip(&alone) {
                    assert_eq!(fresh.class(name).as_deref(), expected.as_deref());
                }
                assert_eq!(fresh.callables("kotlin.text", "format").len(), 4);
                assert_eq!(fresh.callables("kotlin.collections", "map").len(), cp.callables("kotlin.collections", "map").len());
            });
        }
    });
    assert_eq!(fresh.stats().packages, 2);
}
