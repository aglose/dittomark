//! XML: one pass over the bytes into two flat arrays, elements (in document order, each knowing
//! its parent and where its subtree ends) and attributes. Names and values are byte ranges of the
//! source; nothing is copied and entities are decoded only by the rule that needs the text.

#[derive(Clone, Copy, Debug)]
pub struct Elem {
    /// Offset of the `<` that opens the element.
    pub start: u32,
    pub name_start: u32,
    pub name_end: u32,
    /// Offset just past the `>` of the start tag.
    pub open_end: u32,
    /// Offset just past the end tag (or the start tag, if self-closing).
    pub close_end: u32,
    /// Offset of the `<` of the end tag (equal to `open_end` if self-closing).
    pub content_end: u32,
    pub attr_start: u32,
    pub attr_end: u32,
    pub parent: u32,
    /// Index one past this element's last descendant.
    pub end: u32,
    pub depth: u16,
    pub has_child_elems: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Attr {
    pub name_start: u32,
    pub name_end: u32,
    pub value_start: u32,
    pub value_end: u32,
}

pub const NO_ELEM: u32 = u32::MAX;

#[derive(Default)]
pub struct XmlDoc {
    pub elems: Vec<Elem>,
    pub attrs: Vec<Attr>,
    pub line_starts: Vec<u32>,
    /// `<!-- … -->` comments, as byte ranges of their text.
    pub comments: Vec<(u32, u32)>,
    pub errors: u32,
    stack: Vec<u32>,
}

#[inline(always)]
fn is_name_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b':' || b == b'-' || b == b'.' || b >= 0x80
}

#[inline(always)]
fn is_space(b: u8) -> bool {
    b == b' ' || b == b'\n' || b == b'\t' || b == b'\r'
}

impl XmlDoc {
    pub fn parse(&mut self, src: &[u8]) {
        self.elems.clear();
        self.attrs.clear();
        self.line_starts.clear();
        self.comments.clear();
        self.stack.clear();
        self.errors = 0;
        self.line_starts.push(0);
        let n = src.len();
        let mut i = 0usize;
        // Line starts, in one sweep of their own: text between tags is skipped by `<` search below.
        for (k, &b) in src.iter().enumerate() {
            if b == b'\n' {
                self.line_starts.push(k as u32 + 1);
            }
        }
        while i < n {
            // Text: skip to the next tag.
            match src[i..].iter().position(|&b| b == b'<') {
                Some(d) => i += d,
                None => break,
            }
            let tag = i;
            if src[i..].starts_with(b"<!--") {
                let end = find(src, i + 4, b"-->").unwrap_or(n);
                self.comments.push(((i + 4) as u32, end as u32));
                i = (end + 3).min(n);
                continue;
            }
            if src[i..].starts_with(b"<![CDATA[") {
                i = find(src, i + 9, b"]]>").map(|e| e + 3).unwrap_or(n);
                continue;
            }
            if src[i..].starts_with(b"<?") {
                i = find(src, i + 2, b"?>").map(|e| e + 2).unwrap_or(n);
                continue;
            }
            if src[i..].starts_with(b"<!") {
                // DOCTYPE and friends; an internal subset in [ … ] may hold `>`.
                let mut depth = 0i32;
                i += 2;
                while i < n {
                    match src[i] {
                        b'[' => depth += 1,
                        b']' => depth -= 1,
                        b'>' if depth <= 0 => break,
                        _ => {}
                    }
                    i += 1;
                }
                i = (i + 1).min(n);
                continue;
            }
            if i + 1 < n && src[i + 1] == b'/' {
                // End tag.
                let mut j = i + 2;
                let ns = j;
                while j < n && is_name_byte(src[j]) {
                    j += 1;
                }
                let name = &src[ns..j];
                while j < n && src[j] != b'>' {
                    j += 1;
                }
                let after = (j + 1).min(n);
                match self.stack.pop() {
                    Some(top) => {
                        let count = self.elems.len() as u32;
                        let e = &mut self.elems[top as usize];
                        if &src[e.name_start as usize..e.name_end as usize] != name {
                            self.errors += 1;
                        }
                        e.content_end = tag as u32;
                        e.close_end = after as u32;
                        e.end = count;
                    }
                    None => self.errors += 1,
                }
                i = after;
                continue;
            }
            // Start tag.
            let mut j = i + 1;
            let ns = j;
            while j < n && is_name_byte(src[j]) {
                j += 1;
            }
            if j == ns {
                // A stray `<`.
                self.errors += 1;
                i += 1;
                continue;
            }
            let name_end = j;
            let attr_start = self.attrs.len() as u32;
            let mut self_closing = false;
            loop {
                while j < n && is_space(src[j]) {
                    j += 1;
                }
                if j >= n {
                    self.errors += 1;
                    break;
                }
                let b = src[j];
                if b == b'>' {
                    j += 1;
                    break;
                }
                if b == b'/' {
                    self_closing = true;
                    j += 1;
                    while j < n && src[j] != b'>' {
                        j += 1;
                    }
                    j = (j + 1).min(n);
                    break;
                }
                let an = j;
                while j < n && is_name_byte(src[j]) {
                    j += 1;
                }
                if j == an {
                    self.errors += 1;
                    j += 1;
                    continue;
                }
                let ae = j;
                while j < n && is_space(src[j]) {
                    j += 1;
                }
                if j < n && src[j] == b'=' {
                    j += 1;
                    while j < n && is_space(src[j]) {
                        j += 1;
                    }
                    if j < n && (src[j] == b'"' || src[j] == b'\'') {
                        let q = src[j];
                        let vs = j + 1;
                        j = vs;
                        while j < n && src[j] != q {
                            j += 1;
                        }
                        self.attrs.push(Attr { name_start: an as u32, name_end: ae as u32, value_start: vs as u32, value_end: j as u32 });
                        j = (j + 1).min(n);
                        continue;
                    }
                }
                self.errors += 1;
            }
            let idx = self.elems.len() as u32;
            let parent = self.stack.last().copied().unwrap_or(NO_ELEM);
            if parent != NO_ELEM {
                self.elems[parent as usize].has_child_elems = true;
            }
            self.elems.push(Elem {
                start: tag as u32,
                name_start: ns as u32,
                name_end: name_end as u32,
                open_end: j as u32,
                close_end: j as u32,
                content_end: j as u32,
                attr_start,
                attr_end: self.attrs.len() as u32,
                parent,
                end: idx + 1,
                depth: self.stack.len() as u16,
                has_child_elems: false,
            });
            if !self_closing {
                self.stack.push(idx);
            }
            i = j;
        }
        // Unclosed elements run to the end of the file.
        let count = self.elems.len() as u32;
        while let Some(top) = self.stack.pop() {
            self.errors += 1;
            let e = &mut self.elems[top as usize];
            e.end = count;
            e.content_end = n as u32;
            e.close_end = n as u32;
        }
    }

    #[inline]
    pub fn line_of(&self, off: u32) -> u32 {
        self.line_starts.partition_point(|&s| s <= off) as u32
    }

    pub fn line_col(&self, src: &[u8], off: u32) -> (u32, u32) {
        let line = self.line_of(off);
        let start = self.line_starts[(line - 1) as usize] as usize;
        let col = src[start..off as usize].iter().filter(|&&b| (b & 0xC0) != 0x80).count() as u32 + 1;
        (line, col)
    }
}

fn find(src: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    if from >= src.len() {
        return None;
    }
    src[from..].windows(needle.len()).position(|w| w == needle).map(|p| p + from)
}

/// One parsed XML file, as a rule sees it.
pub struct XmlFile<'a> {
    pub path: &'a str,
    pub src: &'a [u8],
    pub doc: &'a XmlDoc,
    /// What kind of resource file it is, from its folder.
    pub kind: crate::rules::XmlKind,
}

impl<'a> XmlFile<'a> {
    #[inline]
    pub fn name(&self, e: u32) -> &'a [u8] {
        let el = &self.doc.elems[e as usize];
        &self.src[el.name_start as usize..el.name_end as usize]
    }

    #[inline]
    pub fn attrs(&self, e: u32) -> &'a [Attr] {
        let el = &self.doc.elems[e as usize];
        // The attribute array lives as long as the document does.
        let all: &'a [Attr] = &self.doc.attrs;
        &all[el.attr_start as usize..el.attr_end as usize]
    }

    #[inline]
    pub fn attr_name(&self, a: &Attr) -> &'a [u8] {
        &self.src[a.name_start as usize..a.name_end as usize]
    }

    #[inline]
    pub fn attr_value(&self, a: &Attr) -> &'a [u8] {
        &self.src[a.value_start as usize..a.value_end as usize]
    }

    /// The attribute with exactly this (prefixed) name.
    pub fn attr(&self, e: u32, name: &[u8]) -> Option<&'a Attr> {
        self.attrs(e).iter().find(|a| self.attr_name(a) == name)
    }

    pub fn attr_str(&self, e: u32, name: &[u8]) -> Option<&'a [u8]> {
        self.attr(e, name).map(|a| self.attr_value(a))
    }

    pub fn children(&self, e: u32) -> XmlChildren<'a> {
        XmlChildren { doc: self.doc, cur: e + 1, end: self.doc.elems[e as usize].end }
    }

    pub fn parent(&self, e: u32) -> Option<u32> {
        let p = self.doc.elems[e as usize].parent;
        if p == NO_ELEM {
            None
        } else {
            Some(p)
        }
    }

    /// The raw text between an element's start and end tags.
    pub fn content(&self, e: u32) -> &'a [u8] {
        let el = &self.doc.elems[e as usize];
        &self.src[el.open_end as usize..el.content_end as usize]
    }

    pub fn root(&self) -> Option<u32> {
        if self.doc.elems.is_empty() {
            None
        } else {
            Some(0)
        }
    }

    /// Every element, in document order.
    pub fn elems(&self) -> std::ops::Range<u32> {
        0..self.doc.elems.len() as u32
    }

    /// An attribute's name without its namespace prefix (`layout_width` of `android:layout_width`).
    #[inline]
    pub fn local(&self, a: &Attr) -> &'a [u8] {
        let n = self.attr_name(a);
        match n.iter().position(|&b| b == b':') {
            Some(i) => &n[i + 1..],
            None => n,
        }
    }

    /// An attribute's namespace prefix (`android` of `android:layout_width`; empty if none).
    #[inline]
    pub fn prefix(&self, a: &Attr) -> &'a [u8] {
        let n = self.attr_name(a);
        match n.iter().position(|&b| b == b':') {
            Some(i) => &n[..i],
            None => &n[..0],
        }
    }

    /// Whether an attribute is in the Android namespace. lintel goes by the conventional prefix
    /// (`android:`), which is what `xmlns:android` is bound to in practice.
    #[inline]
    pub fn is_android(&self, a: &Attr) -> bool {
        self.prefix(a) == b"android"
    }

    /// The `android:` attribute with this local name.
    pub fn android(&self, e: u32, local: &[u8]) -> Option<&'a Attr> {
        self.attrs(e).iter().find(|a| self.is_android(a) && self.local(a) == local)
    }

    /// The value of the `android:` attribute with this local name.
    pub fn android_str(&self, e: u32, local: &[u8]) -> Option<&'a [u8]> {
        self.android(e, local).map(|a| self.attr_value(a))
    }

    /// The attribute with this prefix and local name (`b"app"`, `b"layout_constraintTop_toTopOf"`).
    pub fn attr_ns(&self, e: u32, prefix: &[u8], local: &[u8]) -> Option<&'a Attr> {
        self.attrs(e).iter().find(|a| self.prefix(a) == prefix && self.local(a) == local)
    }

    /// An element's text content with surrounding whitespace removed (raw: entities not decoded).
    pub fn text(&self, e: u32) -> &'a [u8] {
        let mut t = self.content(e);
        while let [first, rest @ ..] = t {
            if is_space(*first) {
                t = rest;
            } else {
                break;
            }
        }
        while let [rest @ .., last] = t {
            if is_space(*last) {
                t = rest;
            } else {
                break;
            }
        }
        t
    }

    /// An element's name as text.
    pub fn name_str(&self, e: u32) -> &'a str {
        std::str::from_utf8(self.name(e)).unwrap_or("")
    }

    pub fn elem(&self, e: u32) -> &'a Elem {
        let all: &'a [Elem] = &self.doc.elems;
        &all[e as usize]
    }

    /// The 1-based line of a byte offset.
    pub fn line_of(&self, off: u32) -> u32 {
        self.doc.line_of(off)
    }

    /// The resource folder this file is in (`values-es`, `layout`), or empty.
    pub fn folder(&self) -> &'a str {
        let mut parts = self.path.rsplit('/');
        parts.next();
        parts.next().unwrap_or("")
    }

    /// The file's name without directory or extension.
    pub fn stem(&self) -> &'a str {
        let name = self.path.rsplit('/').next().unwrap_or(self.path);
        name.split('.').next().unwrap_or(name)
    }
}

pub struct XmlChildren<'a> {
    doc: &'a XmlDoc,
    cur: u32,
    end: u32,
}

impl Iterator for XmlChildren<'_> {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.cur >= self.end {
            return None;
        }
        let c = self.cur;
        self.cur = self.doc.elems[c as usize].end;
        Some(c)
    }
}
