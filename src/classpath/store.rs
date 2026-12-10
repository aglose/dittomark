//! What earlier runs learned of a classpath, in one file.
//!
//! The file belongs to one list of archives, each with the size and time it had, and to one build
//! of this program; anything else and it is not used. It holds
//!
//! - the hash of every package directory and of every class file's name, so that "there is no
//!   such package" and "there is no such class" need no archive;
//! - the names of the builtin classes, which are no class files;
//! - the answers that were asked for, each under its key, as written by `W` and read by `R`.
//!
//! Everything but the class names is read at once; they are the bulk of the file and are read the
//! first time a class is asked for that no earlier run asked for. Each of the two parts has a
//! checksum, and a file that fails it, or is cut short, is as good as absent: a wrong answer must
//! not come out of a damaged file.
//!
//! A file is replaced whole, by writing a new one beside it and renaming it over the old one.

use super::{hash, CallableKind, ClassKind, Null, Origin, Variance};
use super::{Callable, Class, Param, Ty, TyArg, TypeAlias, TypeParam};
use super::{Ann, AnnSource, AnnValue, ClassAnns, Const, MemberAnns, TopAnns};
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

const MAGIC: &[u8; 8] = b"dittolib";
/// Changes with the layout of the file or of an answer in it.
const FORMAT: u64 = 5;
/// The fixed fields before the key.
const HEADER: usize = 88;
/// One entry of the answers' index: where its key and its answer are.
const ENTRY: usize = 16;

fn u64_at(b: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(b[at..at + 8].try_into().unwrap())
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

/// A hash never stored as 0, which marks an empty slot.
fn slot_hash(h: u64) -> u64 {
    h.max(1)
}

/// The hashes of the class names as a table to probe: a power of two of slots, at most half full.
pub(crate) fn class_table(hashes: impl Iterator<Item = u64>, count: usize) -> Vec<u64> {
    let slots = (count * 2).max(16).next_power_of_two();
    let mut table = vec![0u64; slots];
    let mask = slots - 1;
    for h in hashes {
        let h = slot_hash(h);
        let mut i = h as usize & mask;
        while table[i] != 0 && table[i] != h {
            i = (i + 1) & mask;
        }
        table[i] = h;
    }
    table
}

fn in_table(table: &[u64], h: u64) -> bool {
    let h = slot_hash(h);
    let mask = table.len() - 1;
    let mut i = h as usize & mask;
    loop {
        match table[i] {
            0 => return false,
            x if x == h => return true,
            _ => i = (i + 1) & mask,
        }
    }
}

/// A file of an earlier run, read.
pub(crate) struct Loaded {
    /// The file up to the class names.
    bytes: Vec<u8>,
    packages: (usize, usize),
    builtins: (usize, usize),
    /// The answers' index and how many it has; what it points into.
    index: (usize, usize),
    data: usize,
    /// The class names: how many slots, and their checksum. They follow the rest in the file,
    /// which is opened again to read them: it is not held open, so that it can be replaced.
    class_slots: usize,
    class_sum: u64,
    path: PathBuf,
    classes: OnceLock<Option<Vec<u64>>>,
}

impl Loaded {
    /// The file at `path` if it is whole and was written for `key`.
    pub(crate) fn open(path: &Path, key: &[u8]) -> Option<Loaded> {
        let mut file = File::open(path).ok()?;
        let len = file.metadata().ok()?.len();
        let mut head = [0u8; HEADER];
        file.read_exact(&mut head).ok()?;
        if &head[..8] != MAGIC || u64_at(&head, 8) != FORMAT {
            return None;
        }
        let eager = u64_at(&head, 16);
        let sum = u64_at(&head, 24);
        let key_len = u64_at(&head, 32);
        let packages = u64_at(&head, 40);
        let builtins = u64_at(&head, 48);
        let answers = u64_at(&head, 56);
        let data_len = u64_at(&head, 64);
        let class_slots = u64_at(&head, 72);
        let class_sum = u64_at(&head, 80);
        // The parts must add up to the file, and to sizes worth reading.
        if key_len != key.len() as u64 || eager > len || eager > 1 << 31 || !class_slots.is_power_of_two() {
            return None;
        }
        let parts = (HEADER as u64).checked_add(key_len)?.checked_add(packages.checked_mul(8)?)?.checked_add(builtins)?;
        let parts = parts.checked_add(answers.checked_mul(ENTRY as u64)?)?.checked_add(data_len)?;
        if parts != eager || eager.checked_add(class_slots.checked_mul(8)?)? != len {
            return None;
        }
        let mut bytes = vec![0u8; eager as usize];
        bytes[..HEADER].copy_from_slice(&head);
        file.read_exact(&mut bytes[HEADER..]).ok()?;
        if hash(&bytes[32..]) != sum || &bytes[HEADER..HEADER + key.len()] != key {
            return None;
        }
        let packages_at = HEADER + key.len();
        let builtins_at = packages_at + packages as usize * 8;
        let index_at = builtins_at + builtins as usize;
        let data = index_at + answers as usize * ENTRY;
        let loaded = Loaded {
            bytes,
            packages: (packages_at, packages as usize),
            builtins: (builtins_at, builtins as usize),
            index: (index_at, answers as usize),
            data,
            class_slots: class_slots as usize,
            class_sum,
            path: path.to_path_buf(),
            classes: OnceLock::new(),
        };
        // Every answer must lie in the data: then no lookup can run off the end.
        let data_len = data_len as usize;
        for i in 0..loaded.index.1 {
            let e = index_at + i * ENTRY;
            let (ko, kl, bo, bl) = (u32_at(&loaded.bytes, e), u32_at(&loaded.bytes, e + 4), u32_at(&loaded.bytes, e + 8), u32_at(&loaded.bytes, e + 12));
            if ko as usize + kl as usize > data_len || bo as usize + bl as usize > data_len {
                return None;
            }
        }
        Some(loaded)
    }

    /// Whether a package's directory has this hash.
    pub(crate) fn has_package(&self, h: u64) -> bool {
        let (at, n) = self.packages;
        let (mut lo, mut hi) = (0, n);
        while lo < hi {
            let mid = (lo + hi) / 2;
            match u64_at(&self.bytes, at + mid * 8).cmp(&h) {
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
                std::cmp::Ordering::Equal => return true,
            }
        }
        false
    }

    /// The names of the builtin classes, one per line.
    pub(crate) fn builtins(&self) -> &[u8] {
        &self.bytes[self.builtins.0..self.builtins.0 + self.builtins.1]
    }

    fn entry(&self, i: usize) -> (&[u8], &[u8]) {
        let e = self.index.0 + i * ENTRY;
        let (ko, kl, bo, bl) = (u32_at(&self.bytes, e) as usize, u32_at(&self.bytes, e + 4) as usize, u32_at(&self.bytes, e + 8) as usize, u32_at(&self.bytes, e + 12) as usize);
        (&self.bytes[self.data + ko..self.data + ko + kl], &self.bytes[self.data + bo..self.data + bo + bl])
    }

    /// The answer kept under `key`.
    pub(crate) fn get(&self, key: &[u8]) -> Option<&[u8]> {
        let (mut lo, mut hi) = (0, self.index.1);
        while lo < hi {
            let mid = (lo + hi) / 2;
            let (k, blob) = self.entry(mid);
            match k.cmp(key) {
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
                std::cmp::Ordering::Equal => return Some(blob),
            }
        }
        None
    }

    /// Every key and its answer, in the order of the keys.
    pub(crate) fn answers(&self) -> impl Iterator<Item = (&[u8], &[u8])> {
        (0..self.index.1).map(|i| self.entry(i))
    }

    pub(crate) fn answer_count(&self) -> usize {
        self.index.1
    }

    fn package_hashes(&self) -> &[u8] {
        &self.bytes[self.packages.0..self.packages.0 + self.packages.1 * 8]
    }

    /// The table of class names, read on the first call; `None` if that part of the file is
    /// damaged.
    pub(crate) fn class_names(&self) -> Option<&[u64]> {
        self.classes
            .get_or_init(|| {
                // Another run may have replaced the file since: with the same names if it was
                // for the same archives, but after more answers. Its own header says where they
                // are, and the checksum that they are the ones this file had.
                let mut file = File::open(&self.path).ok()?;
                let mut head = [0u8; HEADER];
                file.read_exact(&mut head).ok()?;
                if &head[..8] != MAGIC || u64_at(&head, 8) != FORMAT || u64_at(&head, 72) != self.class_slots as u64 {
                    return None;
                }
                let mut raw = vec![0u8; self.class_slots * 8];
                file.seek(SeekFrom::Start(u64_at(&head, 16))).ok()?;
                file.read_exact(&mut raw).ok()?;
                if hash(&raw) != self.class_sum {
                    return None;
                }
                Some(raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect())
            })
            .as_deref()
    }

    /// Whether a class file's name may have this hash: `Some(false)` is certain, `Some(true)`
    /// is to be checked against the archives, `None` is unknown.
    pub(crate) fn may_have_class(&self, h: u64) -> Option<bool> {
        self.class_names().map(|t| in_table(t, h))
    }
}

/// What a new file is made of.
pub(crate) struct Contents<'a> {
    pub key: &'a [u8],
    /// Sorted, each once.
    pub packages: Packages<'a>,
    pub builtins: &'a [u8],
    /// Sorted by key, each key once.
    pub answers: &'a [(&'a [u8], &'a [u8])],
    pub classes: &'a [u64],
}

pub(crate) enum Packages<'a> {
    Hashes(&'a [u64]),
    /// As they are in a file already.
    Raw(&'a [u8]),
}

impl Loaded {
    pub(crate) fn packages(&self) -> Packages<'_> {
        Packages::Raw(self.package_hashes())
    }
}

/// Writes the file at `path`, through a file beside it that then takes its name. `false` if it
/// could not be written; nothing is left behind then.
pub(crate) fn write(path: &Path, c: &Contents) -> bool {
    let packages_len = match &c.packages {
        Packages::Hashes(h) => h.len() * 8,
        Packages::Raw(r) => r.len(),
    };
    let data_len: usize = c.answers.iter().map(|(k, b)| k.len() + b.len()).sum();
    // The index has 32-bit offsets.
    if data_len > u32::MAX as usize {
        return false;
    }
    let eager = HEADER + c.key.len() + packages_len + c.builtins.len() + c.answers.len() * ENTRY + data_len;
    let mut out = Vec::with_capacity(eager + c.classes.len() * 8);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&FORMAT.to_le_bytes());
    out.extend_from_slice(&(eager as u64).to_le_bytes());
    out.extend_from_slice(&[0u8; 8]);
    for v in [c.key.len(), packages_len / 8, c.builtins.len(), c.answers.len(), data_len, c.classes.len()] {
        out.extend_from_slice(&(v as u64).to_le_bytes());
    }
    out.extend_from_slice(&[0u8; 8]);
    debug_assert_eq!(out.len(), HEADER);
    out.extend_from_slice(c.key);
    match &c.packages {
        Packages::Hashes(h) => h.iter().for_each(|h| out.extend_from_slice(&h.to_le_bytes())),
        Packages::Raw(r) => out.extend_from_slice(r),
    }
    out.extend_from_slice(c.builtins);
    let mut at = 0u32;
    for (k, b) in c.answers {
        out.extend_from_slice(&at.to_le_bytes());
        out.extend_from_slice(&(k.len() as u32).to_le_bytes());
        out.extend_from_slice(&(at + k.len() as u32).to_le_bytes());
        out.extend_from_slice(&(b.len() as u32).to_le_bytes());
        at += (k.len() + b.len()) as u32;
    }
    for (k, b) in c.answers {
        out.extend_from_slice(k);
        out.extend_from_slice(b);
    }
    debug_assert_eq!(out.len(), eager);
    c.classes.iter().for_each(|h| out.extend_from_slice(&h.to_le_bytes()));
    let class_sum = hash(&out[eager..]);
    out[80..88].copy_from_slice(&class_sum.to_le_bytes());
    let sum = hash(&out[32..eager]);
    out[24..32].copy_from_slice(&sum.to_le_bytes());

    let Some(dir) = path.parent() else { return false };
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(format!(".{}.tmp", std::process::id()));
    let tmp = PathBuf::from(tmp);
    let written = File::create(&tmp).and_then(|mut f| f.write_all(&out)).and_then(|_| std::fs::rename(&tmp, path));
    if written.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    written.is_ok()
}

// ---------------------------------------------------------------------------------------------
// Answers as bytes.

/// Writes one answer: its strings once each, then the rest, which names them by number.
pub(crate) struct W {
    strs: Vec<u8>,
    ids: HashMap<Box<str>, u32>,
    body: Vec<u8>,
}

fn varint(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push(v as u8 | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

impl W {
    pub(crate) fn new() -> W {
        W { strs: Vec::new(), ids: HashMap::new(), body: Vec::new() }
    }

    pub(crate) fn u(&mut self, v: u64) {
        varint(&mut self.body, v);
    }

    pub(crate) fn s(&mut self, s: &str) {
        let id = match self.ids.get(s) {
            Some(&id) => id,
            None => {
                let id = self.ids.len() as u32;
                self.ids.insert(s.into(), id);
                varint(&mut self.strs, s.len() as u64);
                self.strs.extend_from_slice(s.as_bytes());
                id
            }
        };
        self.u(id as u64);
    }

    pub(crate) fn finish(self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.strs.len() + self.body.len() + 4);
        varint(&mut out, self.ids.len() as u64);
        out.extend_from_slice(&self.strs);
        out.extend_from_slice(&self.body);
        out
    }

    fn ty(&mut self, t: &Ty) {
        match t {
            Ty::Unknown => self.u(0),
            Ty::Param { name, null } => {
                self.u(1);
                self.s(name);
                self.u(*null as u64);
            }
            Ty::Class { fq, args, null, ext_fn, suspend_fn, flex_mut } => {
                self.u(2);
                self.s(fq);
                self.u(*null as u64 | (*ext_fn as u64) << 2 | (*suspend_fn as u64) << 3 | (*flex_mut as u64) << 4);
                self.u(args.len() as u64);
                for a in args {
                    self.u(a.variance as u64);
                    self.ty(&a.ty);
                }
            }
        }
    }

    fn type_params(&mut self, ps: &[TypeParam]) {
        self.u(ps.len() as u64);
        for p in ps {
            self.s(&p.name);
            self.u(p.variance as u64);
            self.u(p.bounds.len() as u64);
            p.bounds.iter().for_each(|b| self.ty(b));
        }
    }

    pub(crate) fn callable(&mut self, c: &Callable) {
        self.s(&c.name);
        self.u(c.kind as u64);
        match &c.receiver {
            Some(r) => {
                self.u(1);
                self.ty(r);
            }
            None => self.u(0),
        }
        self.u(c.params.len() as u64);
        for (i, p) in c.params.iter().enumerate() {
            self.s(&p.name);
            self.ty(&p.ty);
            let pf = c.param_flags.get(i).copied().unwrap_or(0) as u64;
            self.u(p.has_default as u64 | (p.vararg as u64) << 1 | pf << 2);
        }
        self.ty(&c.ret);
        self.type_params(&c.type_params);
        self.u(c.flags as u64);
    }

    pub(crate) fn class(&mut self, c: &Class) {
        self.s(&c.fq);
        self.u(c.kind as u64);
        self.u(c.origin as u64);
        self.type_params(&c.type_params);
        self.u(c.supertypes.len() as u64);
        c.supertypes.iter().for_each(|t| self.ty(t));
        self.u(c.members.len() as u64);
        c.members.iter().for_each(|m| self.callable(m));
        self.names(&c.nested);
        match &c.companion {
            Some(n) => {
                self.u(1);
                self.s(n);
            }
            None => self.u(0),
        }
        self.names(&c.enum_entries);
        self.u(c.flags as u64);
    }

    pub(crate) fn alias(&mut self, a: &TypeAlias) {
        self.s(&a.fq);
        self.type_params(&a.type_params);
        self.ty(&a.expansion);
        self.u(a.flags as u64);
    }

    pub(crate) fn names(&mut self, names: &[Box<str>]) {
        self.u(names.len() as u64);
        names.iter().for_each(|n| self.s(n));
    }
}

/// Reads one answer. Whatever does not fit sets `bad`, after which every read gives nothing; the
/// caller asks `ok` once at the end and drops what it built if it is not.
pub(crate) struct R<'a> {
    strs: Vec<Arc<str>>,
    b: &'a [u8],
    at: usize,
    bad: bool,
}

fn read_varint(b: &[u8], at: &mut usize) -> Option<u64> {
    let mut v = 0u64;
    let mut shift = 0;
    loop {
        let byte = *b.get(*at)?;
        *at += 1;
        if shift >= 64 {
            return None;
        }
        v |= ((byte & 0x7f) as u64) << shift;
        if byte < 0x80 {
            return Some(v);
        }
        shift += 7;
    }
}

impl<'a> R<'a> {
    pub(crate) fn new(b: &'a [u8]) -> R<'a> {
        let mut r = R { strs: Vec::new(), b, at: 0, bad: false };
        let n = r.len();
        r.strs.reserve(n);
        for _ in 0..n {
            let len = r.len();
            match b.get(r.at..r.at + len).and_then(|s| std::str::from_utf8(s).ok()) {
                Some(s) if !r.bad => {
                    r.strs.push(Arc::from(s));
                    r.at += len;
                }
                _ => {
                    r.bad = true;
                    break;
                }
            }
        }
        r
    }

    /// Whether everything read was there, and nothing is left over.
    pub(crate) fn ok(&self) -> bool {
        !self.bad && self.at == self.b.len()
    }

    pub(crate) fn u(&mut self) -> u64 {
        if self.bad {
            return 0;
        }
        match read_varint(self.b, &mut self.at) {
            Some(v) => v,
            None => {
                self.bad = true;
                0
            }
        }
    }

    /// A count of things that take at least a byte each: more than the bytes left is damage.
    pub(crate) fn len(&mut self) -> usize {
        let n = self.u();
        if n > (self.b.len() - self.at.min(self.b.len())) as u64 {
            self.bad = true;
            return 0;
        }
        n as usize
    }

    pub(crate) fn arc(&mut self) -> Arc<str> {
        let id = self.u() as usize;
        match self.strs.get(id) {
            Some(s) if !self.bad => s.clone(),
            _ => {
                self.bad = true;
                Arc::from("")
            }
        }
    }

    pub(crate) fn s(&mut self) -> Box<str> {
        let id = self.u() as usize;
        match self.strs.get(id) {
            Some(s) if !self.bad => Box::from(&**s),
            _ => {
                self.bad = true;
                Box::from("")
            }
        }
    }

    fn null(&mut self, v: u64) -> Null {
        match v {
            0 => Null::NotNull,
            1 => Null::Nullable,
            2 => Null::Platform,
            _ => {
                self.bad = true;
                Null::NotNull
            }
        }
    }

    fn variance(&mut self) -> Variance {
        match self.u() {
            0 => Variance::Inv,
            1 => Variance::In,
            2 => Variance::Out,
            3 => Variance::Star,
            _ => {
                self.bad = true;
                Variance::Inv
            }
        }
    }

    fn ty(&mut self, depth: u32) -> Ty {
        // Types nest as deep as they are written; a damaged file must not nest without end.
        if depth > 200 {
            self.bad = true;
        }
        if self.bad {
            return Ty::Unknown;
        }
        match self.u() {
            0 => Ty::Unknown,
            1 => {
                let name = self.arc();
                let null = self.u();
                Ty::Param { name, null: self.null(null) }
            }
            2 => {
                let fq = self.arc();
                let bits = self.u();
                if bits > 31 {
                    self.bad = true;
                }
                let n = self.len();
                let mut args = Vec::with_capacity(n);
                for _ in 0..n {
                    let variance = self.variance();
                    args.push(TyArg { variance, ty: self.ty(depth + 1) });
                }
                Ty::Class { fq, args, null: self.null(bits & 3), ext_fn: bits & 4 != 0, suspend_fn: bits & 8 != 0, flex_mut: bits & 16 != 0 }
            }
            _ => {
                self.bad = true;
                Ty::Unknown
            }
        }
    }

    fn type_params(&mut self) -> Vec<TypeParam> {
        let n = self.len();
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            let name = self.s();
            let variance = self.variance();
            let bounds = self.len();
            out.push(TypeParam { name, variance, bounds: (0..bounds).map(|_| self.ty(0)).collect() });
        }
        out
    }

    pub(crate) fn callable(&mut self) -> Callable {
        let name = self.s();
        let kind = match self.u() {
            0 => CallableKind::Fun,
            1 => CallableKind::Prop,
            2 => CallableKind::Ctor,
            3 => CallableKind::JavaField,
            _ => {
                self.bad = true;
                CallableKind::Fun
            }
        };
        let receiver = match self.u() {
            0 => None,
            _ => Some(self.ty(0)),
        };
        let n = self.len();
        let mut params = Vec::with_capacity(n);
        let mut param_flags = Vec::new();
        for i in 0..n {
            let name = self.s();
            let ty = self.ty(0);
            let bits = self.u();
            params.push(Param { name, ty, has_default: bits & 1 != 0, vararg: bits & 2 != 0 });
            let pf = (bits >> 2) as u8;
            if pf != 0 {
                param_flags.resize(i, 0);
                param_flags.push(pf);
            }
        }
        let ret = self.ty(0);
        let type_params = self.type_params();
        Callable { name, kind, receiver, params, ret, type_params, flags: self.u() as u32, param_flags }
    }

    pub(crate) fn class(&mut self) -> Class {
        let fq = self.s();
        let kind = match self.u() {
            0 => ClassKind::Class,
            1 => ClassKind::Interface,
            2 => ClassKind::Object,
            3 => ClassKind::CompanionObject,
            4 => ClassKind::EnumClass,
            5 => ClassKind::EnumEntry,
            6 => ClassKind::AnnotationClass,
            _ => {
                self.bad = true;
                ClassKind::Class
            }
        };
        let origin = match self.u() {
            0 => Origin::Kotlin,
            1 => Origin::Java,
            2 => Origin::Builtin,
            _ => {
                self.bad = true;
                Origin::Java
            }
        };
        let type_params = self.type_params();
        let n = self.len();
        let supertypes = (0..n).map(|_| self.ty(0)).collect();
        let n = self.len();
        let members = (0..n).map(|_| self.callable()).collect();
        let nested = self.names();
        let companion = match self.u() {
            0 => None,
            _ => Some(self.s()),
        };
        let enum_entries = self.names();
        Class { fq, kind, origin, type_params, supertypes, members, nested, companion, enum_entries, flags: self.u() as u32 }
    }

    pub(crate) fn alias(&mut self) -> TypeAlias {
        let fq = self.s();
        let type_params = self.type_params();
        let expansion = self.ty(0);
        TypeAlias { fq, type_params, expansion, flags: self.u() as u32 }
    }

    pub(crate) fn names(&mut self) -> Vec<Box<str>> {
        let n = self.len();
        (0..n).map(|_| self.s()).collect()
    }
}

// ---------------------------------------------------------------------------------------------
// Annotations as bytes.

/// A signed number as an unsigned one with small magnitudes small.
fn zigzag(v: i64) -> u64 {
    ((v << 1) ^ (v >> 63)) as u64
}

fn unzigzag(v: u64) -> i64 {
    (v >> 1) as i64 ^ -((v & 1) as i64)
}

impl W {
    fn ann_value(&mut self, v: &AnnValue) {
        match v {
            AnnValue::Bool(b) => {
                self.u(0);
                self.u(*b as u64);
            }
            AnnValue::Int(i) => {
                self.u(1);
                self.u(zigzag(*i));
            }
            AnnValue::Char(c) => {
                self.u(2);
                self.u(*c as u64);
            }
            AnnValue::Float(f) => {
                self.u(3);
                self.u(f.to_bits());
            }
            AnnValue::Str(s) => {
                self.u(4);
                self.s(s);
            }
            AnnValue::Enum(ty, name) => {
                self.u(5);
                self.s(ty);
                self.s(name);
            }
            AnnValue::Class(c) => {
                self.u(6);
                self.s(c);
            }
            AnnValue::Ann(a) => {
                self.u(7);
                self.ann(a);
            }
            AnnValue::Array(items) => {
                self.u(8);
                self.u(items.len() as u64);
                items.iter().for_each(|i| self.ann_value(i));
            }
            AnnValue::Ref(r) => {
                self.u(9);
                self.s(r);
            }
            AnnValue::Expr(e) => {
                self.u(10);
                self.s(e);
            }
        }
    }

    fn ann(&mut self, a: &Ann) {
        self.s(&a.fq);
        self.u(a.source as u64);
        self.u(a.values.len() as u64);
        for (name, value) in &a.values {
            self.s(name);
            self.ann_value(value);
        }
    }

    pub(crate) fn anns(&mut self, anns: &[Ann]) {
        self.u(anns.len() as u64);
        anns.iter().for_each(|a| self.ann(a));
    }

    pub(crate) fn member_anns(&mut self, m: &MemberAnns) {
        self.s(&m.name);
        self.s(&m.desc);
        self.u(m.access as u64);
        self.anns(&m.anns);
        self.u(m.params.len() as u64);
        m.params.iter().for_each(|p| self.anns(p));
        match &m.constant {
            None => self.u(0),
            Some(Const::Int(i)) => {
                self.u(1);
                self.u(zigzag(*i));
            }
            Some(Const::Float(f)) => {
                self.u(2);
                self.u(f.to_bits());
            }
            Some(Const::Str(s)) => {
                self.u(3);
                self.s(s);
            }
        }
    }

    pub(crate) fn class_anns(&mut self, c: &ClassAnns) {
        self.s(&c.internal);
        self.u(c.access as u64);
        match &c.super_class {
            Some(s) => {
                self.u(1);
                self.s(s);
            }
            None => self.u(0),
        }
        self.names(&c.interfaces);
        self.anns(&c.anns);
        self.u(c.members.len() as u64);
        for m in &c.members {
            match m {
                Some(m) => {
                    self.u(1);
                    self.member_anns(m);
                }
                None => self.u(0),
            }
        }
        self.u(c.defaults.len() as u64);
        for (name, value) in &c.defaults {
            self.s(name);
            self.ann_value(value);
        }
    }

    pub(crate) fn top_anns(&mut self, tops: &[Option<TopAnns>]) {
        self.u(tops.len() as u64);
        for t in tops {
            match t {
                Some(t) => {
                    self.u(1);
                    self.s(&t.facade);
                    self.anns(&t.file);
                    self.member_anns(&t.member);
                }
                None => self.u(0),
            }
        }
    }
}

impl R<'_> {
    fn ann_value(&mut self, depth: u32) -> AnnValue {
        if depth > 64 {
            self.bad = true;
        }
        if self.bad {
            return AnnValue::Bool(false);
        }
        match self.u() {
            0 => AnnValue::Bool(self.u() != 0),
            1 => AnnValue::Int(unzigzag(self.u())),
            2 => AnnValue::Char(self.u() as u16),
            3 => AnnValue::Float(f64::from_bits(self.u())),
            4 => AnnValue::Str(self.s()),
            5 => {
                let ty = self.s();
                AnnValue::Enum(ty, self.s())
            }
            6 => AnnValue::Class(self.s()),
            7 => AnnValue::Ann(Box::new(self.ann(depth + 1))),
            8 => {
                let n = self.len();
                AnnValue::Array((0..n).map(|_| self.ann_value(depth + 1)).collect())
            }
            9 => AnnValue::Ref(self.s()),
            10 => AnnValue::Expr(self.s()),
            _ => {
                self.bad = true;
                AnnValue::Bool(false)
            }
        }
    }

    fn ann(&mut self, depth: u32) -> Ann {
        let fq = self.s();
        let source = match self.u() {
            0 => AnnSource::Visible,
            1 => AnnSource::Invisible,
            2 => AnnSource::External,
            _ => {
                self.bad = true;
                AnnSource::Visible
            }
        };
        let n = self.len();
        let mut values = Vec::with_capacity(n);
        for _ in 0..n {
            let name = self.s();
            values.push((name, self.ann_value(depth)));
        }
        Ann { fq, values, source }
    }

    pub(crate) fn anns(&mut self) -> Vec<Ann> {
        let n = self.len();
        (0..n).map(|_| self.ann(0)).collect()
    }

    pub(crate) fn member_anns(&mut self) -> MemberAnns {
        let name = self.s();
        let desc = self.s();
        let access = self.u() as u16;
        let anns = self.anns();
        let n = self.len();
        let params = (0..n).map(|_| self.anns()).collect();
        let constant = match self.u() {
            0 => None,
            1 => Some(Const::Int(unzigzag(self.u()))),
            2 => Some(Const::Float(f64::from_bits(self.u()))),
            3 => Some(Const::Str(self.s())),
            _ => {
                self.bad = true;
                None
            }
        };
        MemberAnns { name, desc, access, anns, params, constant }
    }

    pub(crate) fn class_anns(&mut self) -> ClassAnns {
        let internal = self.s();
        let access = self.u() as u16;
        let super_class = match self.u() {
            0 => None,
            _ => Some(self.s()),
        };
        let interfaces = self.names();
        let anns = self.anns();
        let n = self.len();
        let mut members = Vec::with_capacity(n);
        for _ in 0..n {
            members.push(match self.u() {
                0 => None,
                _ => Some(self.member_anns()),
            });
        }
        let n = self.len();
        let mut defaults = Vec::with_capacity(n);
        for _ in 0..n {
            let name = self.s();
            defaults.push((name, self.ann_value(0)));
        }
        ClassAnns { internal, access, super_class, interfaces, anns, members, defaults }
    }

    pub(crate) fn top_anns(&mut self) -> Vec<Option<TopAnns>> {
        let n = self.len();
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            out.push(match self.u() {
                0 => None,
                _ => {
                    let facade = self.s();
                    let file = self.anns();
                    Some(TopAnns { facade, file, member: self.member_anns() })
                }
            });
        }
        out
    }
}
