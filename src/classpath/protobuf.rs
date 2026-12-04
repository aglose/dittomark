//! Reading protobuf messages by hand: Kotlin's metadata is protobuf, and the few messages wanted
//! from it do not justify a generated reader.
//!
//! A message is a run of fields, each a tag (field number and wire type) and a value. The caller
//! loops over `field` and takes the values of the numbers it knows, skipping the rest.

use super::Res;

/// Wire types: a varint, 8 fixed bytes, a length and that many bytes, 4 fixed bytes.
pub(crate) const VARINT: u32 = 0;
pub(crate) const FIXED64: u32 = 1;
pub(crate) const BYTES: u32 = 2;
pub(crate) const FIXED32: u32 = 5;

#[derive(Clone)]
pub(crate) struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub(crate) fn new(buf: &'a [u8]) -> Reader<'a> {
        Reader { buf, pos: 0 }
    }

    /// What is left to read.
    pub(crate) fn rest(&self) -> &'a [u8] {
        &self.buf[self.pos..]
    }

    #[inline]
    pub(crate) fn varint(&mut self) -> Res<u64> {
        let mut value = 0u64;
        let mut shift = 0;
        loop {
            let b = *self.buf.get(self.pos).ok_or("protobuf: truncated varint")?;
            self.pos += 1;
            value |= ((b & 0x7f) as u64) << shift;
            if b < 0x80 {
                return Ok(value);
            }
            shift += 7;
            if shift > 63 {
                return Err("protobuf: varint too long");
            }
        }
    }

    /// The next field's number and wire type; `None` at the end of the message.
    #[inline]
    pub(crate) fn field(&mut self) -> Res<Option<(u32, u32)>> {
        if self.pos >= self.buf.len() {
            return Ok(None);
        }
        let tag = self.varint()?;
        Ok(Some(((tag >> 3) as u32, (tag & 7) as u32)))
    }

    /// The value of a length-delimited field: a string, bytes or a nested message.
    #[inline]
    pub(crate) fn bytes(&mut self, wire: u32) -> Res<&'a [u8]> {
        if wire != BYTES {
            return Err("protobuf: expected a length-delimited field");
        }
        let len = self.varint()? as usize;
        let end = self.pos.checked_add(len).filter(|&e| e <= self.buf.len()).ok_or("protobuf: field past the end")?;
        let s = &self.buf[self.pos..end];
        self.pos = end;
        Ok(s)
    }

    /// The value of an int32, enum or bool field.
    #[inline]
    pub(crate) fn int(&mut self, wire: u32) -> Res<i32> {
        if wire != VARINT {
            return Err("protobuf: expected a varint field");
        }
        Ok(self.varint()? as i32)
    }

    /// The values of a repeated int32 field, which may be packed (one length-delimited run of
    /// varints) or not (a field per value): a reader has to take both.
    pub(crate) fn ints(&mut self, wire: u32, out: &mut Vec<i32>) -> Res<()> {
        if wire == VARINT {
            out.push(self.varint()? as i32);
            return Ok(());
        }
        let mut inner = Reader::new(self.bytes(wire)?);
        while inner.pos < inner.buf.len() {
            out.push(inner.varint()? as i32);
        }
        Ok(())
    }

    /// Passes over the value of a field that is not wanted.
    #[inline]
    pub(crate) fn skip(&mut self, wire: u32) -> Res<()> {
        let len = match wire {
            VARINT => return self.varint().map(|_| ()),
            FIXED64 => 8,
            BYTES => self.varint()? as usize,
            FIXED32 => 4,
            _ => return Err("protobuf: unknown wire type"),
        };
        self.pos = self.pos.checked_add(len).filter(|&e| e <= self.buf.len()).ok_or("protobuf: field past the end")?;
        Ok(())
    }
}
