//! Sequence constructors: `sequenceOf`, `generateSequence(seed) { next }`, `emptySequence`.
//! The operations over sequences (`filter`, `map`, `take`, `first`, `toList`, ...) are the
//! functions of `collections.rs` registered on `Sequence`: lazy ones extend the `SeqVal`, the
//! terminal ones pull element by element. `sequence { yield }` is refused (`coroutines`).

use super::util::*;
use super::top;
use crate::rulesrc::allow::{Args, Host, Table};
use crate::rulesrc::spec::RefusalKind;
use crate::rulesrc::value::{Res, SeqSource, SeqVal, Value};
use super::SEQUENCES;
use std::rc::Rc;

fn sequence_of(_h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(seq_of(a.args.iter().map(|x| x.clone().unwrap_or(Value::Null)).collect()))
}

fn generate_sequence(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let seed = a.arg(0);
    let next = need(h, &a, 1, "generateSequence")?.clone();
    Ok(Value::Seq(Rc::new(SeqVal { source: SeqSource::Generate { seed, next }, ops: Vec::new() })))
}

fn never(h: &mut dyn Host, _a: Args<'_>) -> Res<Value> {
    Err(unsup(h, "sequence { yield } is refused"))
}

pub fn register(t: &mut Table) {
    top(SEQUENCES, "sequenceOf", 0, u8::MAX, sequence_of).add(t);
    top(SEQUENCES, "emptySequence", 0, 0, sequence_of).add(t);
    top(SEQUENCES, "generateSequence", 2, 2, generate_sequence).d("generateSequence(seed) { next }; a null seed or a null next ends it").inl().add(t);
    top(SEQUENCES, "sequence", 1, 1, never).refused(RefusalKind::Coroutines).add(t);
}
