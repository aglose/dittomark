//! Conformance of the evaluator with the real Kotlin runtime. Each case is a Kotlin program
//! `tests/rulesrc/conformance/lang/<case>.kt` whose output `<case>.out` was written once by
//! `kotlinc <case>.kt -include-runtime -d x.jar && java -jar x.jar` (`gen.sh` beside them) and
//! committed. Lowering is P-lower's and built concurrently, so each program's IR is built here by
//! hand, statement by statement in the order of the `.kt` (the comments quote the source); when
//! lowering lands, the same `.kt` files run through it against the same `.out`.

use super::build::*;
use crate::rulesrc::allow::BuiltinClass;
use crate::rulesrc::eval::Interp;
use crate::rulesrc::ir::*;
use crate::rulesrc::spec::{ApiGen, StopKind};
use crate::rulesrc::value::Value;

/// Run `main` and compare what it printed with the committed output, line by line.
fn conform(case: &str, expected: &str, b: &B, main: FunId) {
    let (out, stop) = run(&b.p, main);
    if let Some(s) = stop {
        panic!("{case}: stopped: {}\nprinted so far:\n{out}", s.message());
    }
    let (got, want): (Vec<&str>, Vec<&str>) = (out.lines().collect(), expected.lines().collect());
    for (i, (g, w)) in got.iter().zip(want.iter()).enumerate() {
        assert_eq!(g, w, "{case}.out line {}: got {g:?}, the JVM printed {w:?}", i + 1);
    }
    assert_eq!(got.len(), want.len(), "{case}: {} lines printed, the JVM printed {}", got.len(), want.len());
}

fn int_ty(b: &mut B) -> Ty {
    b.ty(ClassRef::Builtin(BuiltinClass::Int), false)
}

fn str_ty(b: &mut B, nullable: bool) -> Ty {
    b.ty(ClassRef::Builtin(BuiltinClass::String), nullable)
}

fn lv(slot: u16) -> LValue {
    LValue::Local(VarRef { depth: 0, slot })
}

fn lv_up(depth: u16, slot: u16) -> LValue {
    LValue::Local(VarRef { depth, slot })
}

fn when_(b: &mut B, subject: Option<ExprId>, subject_slot: Option<u16>, branches: Vec<(Vec<WhenCond>, Option<ExprId>, ExprId)>, els: Option<ExprId>) -> ExprId {
    let branches: Vec<WhenBranch> = branches.into_iter().map(|(c, guard, body)| WhenBranch { conds: c.into(), guard, body }).collect();
    b.e(Expr::When(Box::new(When { subject, subject_slot, branches: branches.into(), els })))
}

fn for_(b: &mut B, binding: Binding, iter: ExprId, body: ExprId, id: LoopId) -> ExprId {
    b.e(Expr::For { binding, iter, body, id })
}

fn range(b: &mut B, from: i32, to: i32) -> ExprId {
    let (x, y) = (b.int(from), b.int(to));
    b.bin(BinOp::RangeTo, x, y)
}

// ---------------------------------------------------------------------------------------------
// basics.kt
// ---------------------------------------------------------------------------------------------

#[test]
fn basics() {
    let mut b = B::new();
    let main = b.reserve();
    let side = b.reserve();
    // slots: a 0, b 1, calls 2, side 3, s 4, i 5, d 6, c 7
    let mut st: Vec<ExprId> = Vec::new();
    macro_rules! pr {
        ($e:expr) => {{
            let x = $e;
            let p = b.pr(x);
            st.push(p);
        }};
    }
    let seven = b.int(7);
    st.push(b.let_(0, seven));
    let m3 = b.int(-3);
    st.push(b.let_(1, m3));
    for op in [BinOp::Add, BinOp::Sub, BinOp::Mul, BinOp::Div, BinOp::Rem] {
        let (x, y) = (b.loc(0), b.loc(1));
        pr!(b.bin(op, x, y));
    }
    let (x, y) = (b.loc(1), b.loc(0));
    pr!(b.bin(BinOp::Rem, x, y));
    let (x, y) = (b.int(2147483647), b.int(1));
    pr!(b.bin(BinOp::Add, x, y));
    let (x, y) = (b.int(2147483647), b.int(2));
    pr!(b.bin(BinOp::Mul, x, y));
    let x = b.int(2147483647);
    let nx = b.un(UnOp::Neg, x);
    let one = b.int(1);
    pr!(b.bin(BinOp::Sub, nx, one));
    let (x, y) = (b.long(10), b.int(1000000000));
    pr!(b.bin(BinOp::Mul, x, y));
    let (x, y) = (b.int(7), b.dbl(2.0));
    pr!(b.bin(BinOp::Div, x, y));
    let (x, y) = (b.dbl(1.0), b.int(3));
    pr!(b.bin(BinOp::Div, x, y));
    for d in [1e7, 1.0e-4, 0.001, 100.0] {
        pr!(b.dbl(d));
    }
    let z = b.dbl(0.0);
    pr!(b.un(UnOp::Neg, z));
    let (x, y) = (b.dbl(0.0), b.dbl(0.0));
    pr!(b.bin(BinOp::Div, x, y));
    let (x, y) = (b.dbl(1.0), b.dbl(0.0));
    pr!(b.bin(BinOp::Div, x, y));
    pr!(b.dbl(123456789.125));
    let (x, y) = (b.dbl(0.1), b.dbl(0.2));
    pr!(b.bin(BinOp::Add, x, y));
    let (x, y) = (b.chr('a'), b.int(1));
    pr!(b.bin(BinOp::Add, x, y));
    let (x, y) = (b.chr('z'), b.chr('a'));
    pr!(b.bin(BinOp::Sub, x, y));
    let (x, y) = (b.chr('c'), b.int(1));
    pr!(b.bin(BinOp::Sub, x, y));
    // 3 < 5 && 5 <= 5
    let (x, y) = (b.int(3), b.int(5));
    let lt = b.bin(BinOp::Lt, x, y);
    let (x, y) = (b.int(5), b.int(5));
    let le = b.bin(BinOp::Le, x, y);
    pr!(b.and(lt, le));
    let (x, y) = (b.s("abc"), b.s("abd"));
    pr!(b.bin(BinOp::Lt, x, y));
    let (x, y) = (b.int(1), b.int(2));
    let gt = b.bin(BinOp::Gt, x, y);
    pr!(b.un(UnOp::Not, gt));
    let a = b.loc(0);
    pr!(b.un(UnOp::Neg, a));
    // var calls = 0; fun side(v: Boolean): Boolean { calls++; return v }
    let z = b.int(0);
    st.push(b.let_(2, z));
    let inc = b.inc(lv_up(1, 2), 1, false);
    let v = b.loc(0);
    let r = b.ret(side, Some(v));
    let body = b.block(&[inc, r]);
    let pv = b.param("v", 0);
    b.def(side, "side", FunKind::Local, vec![pv], 1, body);
    st.push(b.e(Expr::LocalFun { slot: 3, fun: side }));
    let (f, t) = (b.bool(false), b.bool(true));
    let (c1, c2) = (b.f(side, &[f]), b.f(side, &[t]));
    pr!(b.and(c1, c2));
    let (t, f) = (b.bool(true), b.bool(false));
    let (c1, c2) = (b.f(side, &[t]), b.f(side, &[f]));
    pr!(b.or(c1, c2));
    pr!(b.loc(2));
    // val s: String? = null
    let n = b.null();
    st.push(b.let_(4, n));
    let (a1, a2, two, s, q, u, t) = (b.loc(0), b.loc(0), b.int(2), b.loc(4), b.chr('q'), b.unit(), b.bool(true));
    let a2x = b.bin(BinOp::Mul, a2, two);
    pr!(b.tmpl(&[P::S("x="), P::E(a1), P::S(", y="), P::E(a2x), P::S(", s="), P::E(s), P::S(", c="), P::E(q), P::S(", u="), P::E(u), P::S(", t="), P::E(t)]));
    let (x, one, two) = (b.s("a"), b.int(1), b.int(2));
    let a1 = b.bin(BinOp::Add, x, one);
    pr!(b.bin(BinOp::Add, a1, two));
    let (s, bang) = (b.loc(4), b.s("!"));
    pr!(b.bin(BinOp::Add, s, bang));
    // var i = 5
    let five = b.int(5);
    st.push(b.let_(5, five));
    pr!(b.inc(lv(5), 1, false));
    pr!(b.inc(lv(5), 1, true));
    let ten = b.int(10);
    st.push(b.aug(lv(5), BinOp::Add, ten));
    pr!(b.loc(5));
    for (op, k) in [(BinOp::Sub, 2), (BinOp::Mul, 3), (BinOp::Div, 4), (BinOp::Rem, 5)] {
        let k = b.int(k);
        st.push(b.aug(lv(5), op, k));
    }
    pr!(b.loc(5));
    let d = b.dbl(1.5);
    st.push(b.let_(6, d));
    let one = b.int(1);
    st.push(b.aug(lv(6), BinOp::Add, one));
    pr!(b.loc(6));
    let c = b.chr('a');
    st.push(b.let_(7, c));
    st.push(b.inc(lv(7), 1, false));
    pr!(b.loc(7));
    pr!(range(&mut b, 1, 5));
    let five = b.int(5);
    let r = range(&mut b, 1, 10);
    pr!(b.bin(BinOp::In, five, r));
    let ten = b.int(10);
    let (x, y) = (b.int(1), b.int(10));
    let ru = b.bin(BinOp::RangeUntil, x, y);
    pr!(b.bin(BinOp::NotIn, ten, ru));
    let (x, y) = (b.int(1), b.int(1));
    pr!(b.bin(BinOp::RangeUntil, x, y));
    let (x, y) = (b.long(3), b.int(2));
    pr!(b.bin(BinOp::Gt, x, y));
    let body = b.block(&st);
    b.def(main, "main", FunKind::TopLevel, vec![], 8, body);
    conform("basics", include_str!("../../tests/rulesrc/conformance/lang/basics.out"), &b, main);
}

// ---------------------------------------------------------------------------------------------
// control.kt
// ---------------------------------------------------------------------------------------------

#[test]
fn control() {
    let mut b = B::new();
    let any_n = b.ty(ClassRef::Builtin(BuiltinClass::Any), true);
    // fun classify(x: Any?): String = when (x) { ... }
    let classify = b.reserve();
    {
        let x = b.loc(0);
        let null = b.null();
        let (zero, one) = (b.int(0), b.int(1));
        let sn = b.s("null");
        let small = b.s("small");
        let x2 = b.loc(0);
        let z = b.int(0);
        let neg = b.bin(BinOp::Lt, x2, z);
        let (ns, is) = (b.s("negative"), b.s("int"));
        let ifn = b.if_(neg, ns, Some(is));
        let x3 = b.loc(0);
        let st = b.tmpl(&[P::S("string "), P::E(x3)]);
        let other = b.s("other");
        let it = int_ty(&mut b);
        let stt = str_ty(&mut b, false);
        let w = when_(
            &mut b,
            Some(x),
            None,
            vec![
                (vec![WhenCond::Value(null)], None, sn),
                (vec![WhenCond::Value(zero), WhenCond::Value(one)], None, small),
                (vec![WhenCond::Is { ty: it, negated: false }], None, ifn),
                (vec![WhenCond::Is { ty: stt, negated: false }], None, st),
            ],
            Some(other),
        );
        let mut px = b.param("x", 0);
        px.ty = Some(any_n);
        b.def(classify, "classify", FunKind::TopLevel, vec![px], 1, w);
    }
    // fun grade(n: Int): String = when { n >= 90 -> "A"; n >= 80 -> "B"; else -> "C" }
    let grade = b.reserve();
    {
        let (n1, k90) = (b.loc(0), b.int(90));
        let c1 = b.bin(BinOp::Ge, n1, k90);
        let (n2, k80) = (b.loc(0), b.int(80));
        let c2 = b.bin(BinOp::Ge, n2, k80);
        let (a, bb, c) = (b.s("A"), b.s("B"), b.s("C"));
        let w = when_(&mut b, None, None, vec![(vec![WhenCond::Value(c1)], None, a), (vec![WhenCond::Value(c2)], None, bb)], Some(c));
        let pn = b.param("n", 0);
        b.def(grade, "grade", FunKind::TopLevel, vec![pn], 1, w);
    }
    // fun ranges(n: Int): String = when (n) { in 1..9 -> "digit"; !in 0..99 -> "big"; else -> "two" }
    let ranges = b.reserve();
    {
        let n = b.loc(0);
        let r1 = range(&mut b, 1, 9);
        let r2 = range(&mut b, 0, 99);
        let (d, bg, tw) = (b.s("digit"), b.s("big"), b.s("two"));
        let w = when_(&mut b, Some(n), None, vec![(vec![WhenCond::In { range: r1, negated: false }], None, d), (vec![WhenCond::In { range: r2, negated: true }], None, bg)], Some(tw));
        let pn = b.param("n", 0);
        b.def(ranges, "ranges", FunKind::TopLevel, vec![pn], 1, w);
    }
    // fun guarded(x: Any): String = when (x) { is Int if x > 10 -> "big int"; is Int -> "int"; else -> "other" }
    let guarded = b.reserve();
    {
        let x = b.loc(0);
        let (xg, ten) = (b.loc(0), b.int(10));
        let g = b.bin(BinOp::Gt, xg, ten);
        let (bi, i, o) = (b.s("big int"), b.s("int"), b.s("other"));
        let it = int_ty(&mut b);
        let w = when_(&mut b, Some(x), None, vec![(vec![WhenCond::Is { ty: it, negated: false }], Some(g), bi), (vec![WhenCond::Is { ty: it, negated: false }], None, i)], Some(o));
        let px = b.param("x", 0);
        b.def(guarded, "guarded", FunKind::TopLevel, vec![px], 1, w);
    }
    let main = b.reserve();
    // slots: i 0, n 1, ch 2, m 3, k 4, v 5, e 6, list 7, idx 8, v' 9, x 10, y 11, z 12, j 13
    let mut st: Vec<ExprId> = Vec::new();
    macro_rules! pr {
        ($e:expr) => {{
            let x = $e;
            let p = b.pr(x);
            st.push(p);
        }};
    }
    let null = b.null();
    pr!(b.f(classify, &[null]));
    for v in [1, -5, 42] {
        let x = b.int(v);
        pr!(b.f(classify, &[x]));
    }
    let hi = b.s("hi");
    pr!(b.f(classify, &[hi]));
    let d = b.dbl(2.5);
    pr!(b.f(classify, &[d]));
    for v in [95, 85, 10] {
        let x = b.int(v);
        pr!(b.f(grade, &[x]));
    }
    for v in [5, 50, 500, -1] {
        let x = b.int(v);
        pr!(b.f(ranges, &[x]));
    }
    for v in [11, 3] {
        let x = b.int(v);
        pr!(b.f(guarded, &[x]));
    }
    let x = b.s("x");
    pr!(b.f(guarded, &[x]));
    // for (i in 0 until 3) println("u$i")
    let (z, three) = (b.int(0), b.int(3));
    let it = b.bin(BinOp::RangeUntil, z, three);
    let i = b.loc(0);
    let t = b.tmpl(&[P::S("u"), P::E(i)]);
    let body = b.pr(t);
    st.push(for_(&mut b, Binding::Slot(0), it, body, 0));
    // for (i in 1..10) { if (i % 2 == 0) continue; if (i > 7) break; println("odd $i") }
    let (i, two, z) = (b.loc(0), b.int(2), b.int(0));
    let m = b.bin(BinOp::Rem, i, two);
    let c = b.bin(BinOp::Eq, m, z);
    let k = b.e(Expr::Continue(LoopRef { owner: main, id: 1 }));
    let if1 = b.if_(c, k, None);
    let (i, seven) = (b.loc(0), b.int(7));
    let c = b.bin(BinOp::Gt, i, seven);
    let br = b.e(Expr::Break(LoopRef { owner: main, id: 1 }));
    let if2 = b.if_(c, br, None);
    let i = b.loc(0);
    let t = b.tmpl(&[P::S("odd "), P::E(i)]);
    let p = b.pr(t);
    let body = b.block(&[if1, if2, p]);
    let r = range(&mut b, 1, 10);
    st.push(for_(&mut b, Binding::Slot(0), r, body, 1));
    // outer@ for (i in 1..3) { for (j in 1..3) { if (j == 2) continue@outer; if (i == 3) break@outer; println("$i,$j") } }
    let (j, two) = (b.loc(13), b.int(2));
    let c = b.bin(BinOp::Eq, j, two);
    let k = b.e(Expr::Continue(LoopRef { owner: main, id: 2 }));
    let if1 = b.if_(c, k, None);
    let (i, three) = (b.loc(0), b.int(3));
    let c = b.bin(BinOp::Eq, i, three);
    let br = b.e(Expr::Break(LoopRef { owner: main, id: 2 }));
    let if2 = b.if_(c, br, None);
    let (i, j) = (b.loc(0), b.loc(13));
    let t = b.tmpl(&[P::E(i), P::S(","), P::E(j)]);
    let p = b.pr(t);
    let inner_body = b.block(&[if1, if2, p]);
    let r = range(&mut b, 1, 3);
    let inner = for_(&mut b, Binding::Slot(13), r, inner_body, 3);
    let r = range(&mut b, 1, 3);
    st.push(for_(&mut b, Binding::Slot(0), r, inner, 2));
    // var n = 0; while (n < 3) { println("w$n"); n++ }
    let z = b.int(0);
    st.push(b.let_(1, z));
    let (n, three) = (b.loc(1), b.int(3));
    let c = b.bin(BinOp::Lt, n, three);
    let n = b.loc(1);
    let t = b.tmpl(&[P::S("w"), P::E(n)]);
    let p = b.pr(t);
    let inc = b.inc(lv(1), 1, false);
    let body = b.block(&[p, inc]);
    st.push(b.e(Expr::While { cond: c, body, do_while: false, id: 4 }));
    // do { println("d$n"); n-- } while (n > 1)
    let n = b.loc(1);
    let t = b.tmpl(&[P::S("d"), P::E(n)]);
    let p = b.pr(t);
    let dec = b.inc(lv(1), -1, false);
    let body = b.block(&[p, dec]);
    let (n, one) = (b.loc(1), b.int(1));
    let c = b.bin(BinOp::Gt, n, one);
    st.push(b.e(Expr::While { cond: c, body, do_while: true, id: 5 }));
    // for (ch in "héy") println(ch)
    let s = b.s("h\u{e9}y");
    let ch = b.loc(2);
    let p = b.pr(ch);
    st.push(for_(&mut b, Binding::Slot(2), s, p, 6));
    // val m = mutableMapOf("a" to 1, "b" to 2)
    let (a, one) = (b.s("a"), b.int(1));
    let p1 = b.m(a, "to", &[one]);
    let (bs, two) = (b.s("b"), b.int(2));
    let p2 = b.m(bs, "to", &[two]);
    let mm = b.top("mutableMapOf", &[p1, p2]);
    st.push(b.let_(3, mm));
    // for ((k, v) in m) println("$k=$v")
    let m = b.loc(3);
    let (k, v) = (b.loc(4), b.loc(5));
    let t = b.tmpl(&[P::E(k), P::S("="), P::E(v)]);
    let p = b.pr(t);
    st.push(for_(&mut b, Binding::Destructure(Box::new([Some(4), Some(5)])), m, p, 7));
    // for (e in m) println(e)
    let m = b.loc(3);
    let e = b.loc(6);
    let p = b.pr(e);
    st.push(for_(&mut b, Binding::Slot(6), m, p, 8));
    // val list = listOf(10, 20, 30); for ((idx, v) in list.withIndex()) println("$idx:$v")
    let xs = [b.int(10), b.int(20), b.int(30)];
    let l = b.top("listOf", &xs);
    st.push(b.let_(7, l));
    let l = b.loc(7);
    let wi = b.m(l, "withIndex", &[]);
    let (ix, v) = (b.loc(8), b.loc(9));
    let t = b.tmpl(&[P::E(ix), P::S(":"), P::E(v)]);
    let p = b.pr(t);
    st.push(for_(&mut b, Binding::Destructure(Box::new([Some(8), Some(9)])), wi, p, 9));
    // val x = if (n > 0) "pos" else "nonpos"; println(x)
    let (n, z) = (b.loc(1), b.int(0));
    let c = b.bin(BinOp::Gt, n, z);
    let (pos, np) = (b.s("pos"), b.s("nonpos"));
    let iff = b.if_(c, pos, Some(np));
    st.push(b.let_(10, iff));
    pr!(b.loc(10));
    // val y = when (val z = n * 10) { 10 -> "ten $z"; else -> "other $z" }; println(y)
    let (n, ten) = (b.loc(1), b.int(10));
    let subj = b.bin(BinOp::Mul, n, ten);
    let ten = b.int(10);
    let z = b.loc(12);
    let tt = b.tmpl(&[P::S("ten "), P::E(z)]);
    let z = b.loc(12);
    let ot = b.tmpl(&[P::S("other "), P::E(z)]);
    let w = when_(&mut b, Some(subj), Some(12), vec![(vec![WhenCond::Value(ten)], None, tt)], Some(ot));
    st.push(b.let_(11, w));
    pr!(b.loc(11));
    // for (i in 5 downTo 1 step 2) println("down $i")
    let (five, one, two) = (b.int(5), b.int(1), b.int(2));
    let dt = b.m(five, "downTo", &[one]);
    let stp = b.m(dt, "step", &[two]);
    let i = b.loc(0);
    let t = b.tmpl(&[P::S("down "), P::E(i)]);
    let p = b.pr(t);
    st.push(for_(&mut b, Binding::Slot(0), stp, p, 10));
    let body = b.block(&st);
    b.def(main, "main", FunKind::TopLevel, vec![], 14, body);
    conform("control", include_str!("../../tests/rulesrc/conformance/lang/control.out"), &b, main);
}

// ---------------------------------------------------------------------------------------------
// functions.kt
// ---------------------------------------------------------------------------------------------

#[test]
fn functions() {
    let mut b = B::new();
    // fun greet(name: String, greeting: String = "Hello", punct: String = "!") = "$greeting, $name$punct"
    let greet = b.reserve();
    {
        let (g, n, p) = (b.loc(1), b.loc(0), b.loc(2));
        let t = b.tmpl(&[P::E(g), P::S(", "), P::E(n), P::E(p)]);
        let pn = b.param("name", 0);
        let h = b.s("Hello");
        let pg = b.dparam("greeting", 1, h);
        let bang = b.s("!");
        let pp = b.dparam("punct", 2, bang);
        b.def(greet, "greet", FunKind::TopLevel, vec![pn, pg, pp], 3, t);
    }
    // fun fib(n: Int): Int = if (n < 2) n else fib(n - 1) + fib(n - 2)
    let fib = b.reserve();
    {
        let (n, two) = (b.loc(0), b.int(2));
        let c = b.bin(BinOp::Lt, n, two);
        let n = b.loc(0);
        let (n1, one) = (b.loc(0), b.int(1));
        let a1 = b.bin(BinOp::Sub, n1, one);
        let f1 = b.f(fib, &[a1]);
        let (n2, two) = (b.loc(0), b.int(2));
        let a2 = b.bin(BinOp::Sub, n2, two);
        let f2 = b.f(fib, &[a2]);
        let sum = b.bin(BinOp::Add, f1, f2);
        let body = b.if_(c, n, Some(sum));
        let pn = b.param("n", 0);
        b.def(fib, "fib", FunKind::TopLevel, vec![pn], 1, body);
    }
    // fun String.shout(): String = "$this!!"
    let shout = b.reserve();
    {
        let th = b.ext_this(0);
        let t = b.tmpl(&[P::E(th), P::S("!!")]);
        b.def(shout, "shout", FunKind::TopLevel, vec![], 0, t);
        let st = str_ty(&mut b, false);
        b.fun_mut(shout).receiver = Some(st);
    }
    // fun firstEven(xs: List<Int>): Int? { xs.forEach { if (it % 2 == 0) return it }; return null }
    let first_even = b.reserve();
    {
        let (it, two, z) = (b.loc(0), b.int(2), b.int(0));
        let m = b.bin(BinOp::Rem, it, two);
        let c = b.bin(BinOp::Eq, m, z);
        let it = b.loc(0);
        let r = b.ret(first_even, Some(it));
        let body = b.if_(c, r, None);
        let lam = b.lambda(&["it"], 1, body);
        let xs = b.loc(0);
        let lamv = b.lam(lam);
        let fe = b.m(xs, "forEach", &[lamv]);
        let n = b.null();
        let r = b.ret(first_even, Some(n));
        let body = b.block(&[fe, r]);
        let px = b.param("xs", 0);
        b.def(first_even, "firstEven", FunKind::TopLevel, vec![px], 1, body);
    }
    // fun labeled(xs: List<Int>): Int { var sum = 0; xs.forEach { if (it > 2) return@forEach; sum += it }; return sum }
    let labeled = b.reserve();
    {
        let lam = b.reserve();
        let (it, two) = (b.loc(0), b.int(2));
        let c = b.bin(BinOp::Gt, it, two);
        let r = b.ret_lambda(lam, None);
        let iff = b.if_(c, r, None);
        let it = b.loc(0);
        let add = b.aug(lv_up(1, 1), BinOp::Add, it);
        let body = b.block(&[iff, add]);
        let pit = b.param("it", 0);
        b.def(lam, "", FunKind::Lambda, vec![pit], 1, body);
        let fe_label = b.sym("forEach");
        b.fun_mut(lam).label = Some(fe_label);
        let z = b.int(0);
        let d = b.let_(1, z);
        let xs = b.loc(0);
        let lamv = b.lam(lam);
        let fe = b.m(xs, "forEach", &[lamv]);
        let s = b.loc(1);
        let r = b.ret(labeled, Some(s));
        let body = b.block(&[d, fe, r]);
        let px = b.param("xs", 0);
        b.def(labeled, "labeled", FunKind::TopLevel, vec![px], 2, body);
    }
    // fun counter(): () -> Int { var c = 0; return { c++; c } }
    let counter = b.reserve();
    {
        let inc = b.inc(lv_up(1, 0), 1, false);
        let c = b.up(1, 0);
        let body = b.block(&[inc, c]);
        let lam = b.lambda(&[], 0, body);
        let z = b.int(0);
        let d = b.let_(0, z);
        let lamv = b.lam(lam);
        let r = b.ret(counter, Some(lamv));
        let body = b.block(&[d, r]);
        b.def(counter, "counter", FunKind::TopLevel, vec![], 1, body);
    }
    // fun apply2(f: (Int) -> Int, x: Int): Int = f(f(x))
    let apply2 = b.reserve();
    {
        let (f1, f2, x) = (b.loc(0), b.loc(0), b.loc(1));
        let inner = b.call(Callee::Invoke, Recv::Expr(f2), &[x]);
        let outer = b.call(Callee::Invoke, Recv::Expr(f1), &[inner]);
        let (pf, px) = (b.param("f", 0), b.param("x", 1));
        b.def(apply2, "apply2", FunKind::TopLevel, vec![pf, px], 2, outer);
    }
    // fun twice(x: Int) = x * 2
    let twice = b.reserve();
    {
        let (x, two) = (b.loc(0), b.int(2));
        let body = b.bin(BinOp::Mul, x, two);
        let px = b.param("x", 0);
        b.def(twice, "twice", FunKind::TopLevel, vec![px], 1, body);
    }
    // fun loopOut(xs: List<Int?>): String  (slots: xs 0, out 1, x 2, v 3)
    let loop_out = b.reserve();
    {
        let e = b.s("");
        let d_out = b.let_(1, e);
        // val v = x ?: run { out += "n"; continue }
        let n = b.s("n");
        let add_n = b.aug(lv_up(1, 1), BinOp::Add, n);
        let k = b.e(Expr::Continue(LoopRef { owner: loop_out, id: 0 }));
        let rb = b.block(&[add_n, k]);
        let run_lam = b.lambda(&[], 0, rb);
        let rl = b.lam(run_lam);
        let run = b.top("run", &[rl]);
        let x = b.loc(2);
        let el = b.elvis(x, run);
        let dv = b.let_(3, el);
        // if (v > 5) break
        let (v, five) = (b.loc(3), b.int(5));
        let c = b.bin(BinOp::Gt, v, five);
        let br = b.e(Expr::Break(LoopRef { owner: loop_out, id: 0 }));
        let if1 = b.if_(c, br, None);
        // xs.forEach { if (it == v) return@forEach }
        let lam = b.reserve();
        let (it, v) = (b.loc(0), b.up(1, 3));
        let c = b.bin(BinOp::Eq, it, v);
        let r = b.ret_lambda(lam, None);
        let body = b.if_(c, r, None);
        let pit = b.param("it", 0);
        b.def(lam, "", FunKind::Lambda, vec![pit], 1, body);
        let xs = b.loc(0);
        let lamv = b.lam(lam);
        let fe = b.m(xs, "forEach", &[lamv]);
        // out += v
        let v = b.loc(3);
        let app = b.aug(lv(1), BinOp::Add, v);
        let body = b.block(&[dv, if1, fe, app]);
        let xs = b.loc(0);
        let fl = for_(&mut b, Binding::Slot(2), xs, body, 0);
        let o = b.loc(1);
        let r = b.ret(loop_out, Some(o));
        let body = b.block(&[d_out, fl, r]);
        let px = b.param("xs", 0);
        b.def(loop_out, "loopOut", FunKind::TopLevel, vec![px], 4, body);
    }
    // fun unitBody() { println("in unitBody") }
    let unit_body = b.reserve();
    {
        let p = b.pr_s("in unitBody");
        let body = b.block(&[p]);
        b.def(unit_body, "unitBody", FunKind::TopLevel, vec![], 0, body);
    }
    let main = b.reserve();
    // slots: c1 0, c2 1, total 2, add 3, sq 4, fact 5, lazyLocal 6
    let mut st: Vec<ExprId> = Vec::new();
    macro_rules! pr {
        ($e:expr) => {{
            let x = $e;
            let p = b.pr(x);
            st.push(p);
        }};
    }
    let ann = b.s("Ann");
    pr!(b.f(greet, &[ann]));
    let (bob, hi) = (b.s("Bob"), b.s("Hi"));
    pr!(b.f(greet, &[bob, hi]));
    let (cy, q) = (b.s("Cy"), b.s("?"));
    pr!(b.call_named(Callee::Fun(greet), Recv::None, &[(None, cy), (Some("punct"), q)]));
    let (yo, di) = (b.s("Yo"), b.s("Di"));
    pr!(b.call_named(Callee::Fun(greet), Recv::None, &[(Some("greeting"), yo), (Some("name"), di)]));
    let k = b.int(15);
    pr!(b.f(fib, &[k]));
    let hey = b.s("hey");
    pr!(b.call(Callee::Ext(Box::new([shout])), Recv::Expr(hey), &[]));
    let xs = [b.int(1), b.int(3), b.int(4), b.int(6)];
    let l = b.top("listOf", &xs);
    pr!(b.f(first_even, &[l]));
    let xs = [b.int(1), b.int(3)];
    let l = b.top("listOf", &xs);
    pr!(b.f(first_even, &[l]));
    let xs = [b.int(1), b.int(2), b.int(3), b.int(4)];
    let l = b.top("listOf", &xs);
    pr!(b.f(labeled, &[l]));
    let c = b.f(counter, &[]);
    st.push(b.let_(0, c));
    let c = b.f(counter, &[]);
    st.push(b.let_(1, c));
    for slot in [0, 0, 1] {
        let f = b.loc(slot);
        pr!(b.call(Callee::Invoke, Recv::Expr(f), &[]));
    }
    // apply2({ it + 3 }, 1)
    let (it, three) = (b.loc(0), b.int(3));
    let body = b.bin(BinOp::Add, it, three);
    let lam = b.lambda(&["it"], 1, body);
    let (lamv, one) = (b.lam(lam), b.int(1));
    pr!(b.f(apply2, &[lamv, one]));
    let rf = b.e(Expr::CallableRef(RefTarget::Fun(twice)));
    let five = b.int(5);
    pr!(b.f(apply2, &[rf, five]));
    // var total = 0; fun add(n: Int) { total += n }; add(3); add(4); println(total)
    let z = b.int(0);
    st.push(b.let_(2, z));
    let add = b.reserve();
    let n = b.loc(0);
    let a = b.aug(lv_up(1, 2), BinOp::Add, n);
    let body = b.block(&[a]);
    let pn = b.param("n", 0);
    b.def(add, "add", FunKind::Local, vec![pn], 1, body);
    st.push(b.e(Expr::LocalFun { slot: 3, fun: add }));
    let three = b.int(3);
    st.push(b.f(add, &[three]));
    let (slot, four) = (b.loc(3), b.int(4));
    st.push(b.call(Callee::Invoke, Recv::Expr(slot), &[four]));
    pr!(b.loc(2));
    // val sq = fun(x: Int): Int { return x * x }; println(sq(7))
    let sq = b.reserve();
    let (x1, x2) = (b.loc(0), b.loc(0));
    let m = b.bin(BinOp::Mul, x1, x2);
    let r = b.ret(sq, Some(m));
    let body = b.block(&[r]);
    let px = b.param("x", 0);
    b.def(sq, "", FunKind::Anonymous, vec![px], 1, body);
    let sl = b.lam(sq);
    st.push(b.let_(4, sl));
    let (f, seven) = (b.loc(4), b.int(7));
    pr!(b.call(Callee::Invoke, Recv::Expr(f), &[seven]));
    // "abc".let { it + "d" }
    let (it, d) = (b.loc(0), b.s("d"));
    let body = b.bin(BinOp::Add, it, d);
    let lam = b.lambda(&["it"], 1, body);
    let (abc, lamv) = (b.s("abc"), b.lam(lam));
    pr!(b.m(abc, "let", &[lamv]));
    // run { 5 + 5 }
    let (x, y) = (b.int(5), b.int(5));
    let body = b.bin(BinOp::Add, x, y);
    let lam = b.lambda(&[], 0, body);
    let lamv = b.lam(lam);
    pr!(b.top("run", &[lamv]));
    // fun fact(n: Int): Long = if (n <= 1) 1L else n * fact(n - 1); println(fact(20))
    let fact = b.reserve();
    let (n, one) = (b.loc(0), b.int(1));
    let c = b.bin(BinOp::Le, n, one);
    let l1 = b.long(1);
    let (n, n2, one) = (b.loc(0), b.loc(0), b.int(1));
    let nm1 = b.bin(BinOp::Sub, n2, one);
    let rec = b.f(fact, &[nm1]);
    let mul = b.bin(BinOp::Mul, n, rec);
    let body = b.if_(c, l1, Some(mul));
    let pn = b.param("n", 0);
    b.def(fact, "fact", FunKind::Local, vec![pn], 1, body);
    st.push(b.e(Expr::LocalFun { slot: 5, fun: fact }));
    let twenty = b.int(20);
    pr!(b.f(fact, &[twenty]));
    // listOf(1, 2, 3).map { it * it }
    let (a, bb) = (b.loc(0), b.loc(0));
    let body = b.bin(BinOp::Mul, a, bb);
    let lam = b.lambda(&["it"], 1, body);
    let xs = [b.int(1), b.int(2), b.int(3)];
    let l = b.top("listOf", &xs);
    let lamv = b.lam(lam);
    pr!(b.m(l, "map", &[lamv]));
    let xs = [b.int(1), b.null(), b.int(2), b.int(9), b.int(3)];
    let l = b.top("listOf", &xs);
    pr!(b.f(loop_out, &[l]));
    pr!(b.f(unit_body, &[]));
    // val lazyLocal by lazy { println("init lazyLocal"); "LL" }
    let p = b.pr_s("init lazyLocal");
    let ll = b.s("LL");
    let body = b.block(&[p, ll]);
    let lam = b.lambda(&[], 0, body);
    let lamv = b.lam(lam);
    let lz = b.top("lazy", &[lamv]);
    st.push(b.e(Expr::Let { slot: 6, init: Some(lz), delegated: true }));
    st.push(b.pr_s("before"));
    for _ in 0..2 {
        pr!(b.e(Expr::DelegatedLocal(VarRef { depth: 0, slot: 6 })));
    }
    let body = b.block(&st);
    b.def(main, "main", FunKind::TopLevel, vec![], 7, body);
    conform("functions", include_str!("../../tests/rulesrc/conformance/lang/functions.out"), &b, main);
}

// ---------------------------------------------------------------------------------------------
// classes.kt
// ---------------------------------------------------------------------------------------------

#[test]
fn classes() {
    let mut b = B::new();
    let this0 = ThisRef { depth: 0, slot: RecvSlot::Dispatch };
    // open class Base(val name: String) { init { println("Base init $name") }; open fun describe() = "Base($name)"; fun hello() = "hello from ${describe()}" }
    let base = b.class("Base", ClassKind::Class);
    b.cls(base).mods.open = true;
    let pn = b.param("name", 0);
    b.cls(base).ctor_params = Box::new([pn]);
    b.cls(base).ctor_frame = 1;
    b.ctor_val(base, "name", 0);
    let n = b.loc(0);
    let t = b.tmpl(&[P::S("Base init "), P::E(n)]);
    let p = b.pr(t);
    b.init_step(base, InitStep::Block(p));
    let describe = b.reserve();
    let n = b.get_this("name");
    let t = b.tmpl(&[P::S("Base("), P::E(n), P::S(")")]);
    b.method(base, describe, "describe", vec![], 0, t);
    b.fun_mut(describe).mods.open = true;
    let hello = b.reserve();
    let th = b.this_(0);
    let d = b.m(th, "describe", &[]);
    let t = b.tmpl(&[P::S("hello from "), P::E(d)]);
    b.method(base, hello, "hello", vec![], 0, t);
    // class Derived(name: String, val extra: Int) : Base("D-$name") { val tag; init; val later; init; override fun describe() }
    let derived = b.class("Derived", ClassKind::Class);
    b.cls(derived).superclass = Some(SuperRef::Project(base));
    b.inherit_fields(derived, base);
    let (pn, pe) = (b.param("name", 0), b.param("extra", 1));
    b.cls(derived).ctor_params = Box::new([pn, pe]);
    b.cls(derived).ctor_frame = 2;
    let n = b.loc(0);
    let sa = b.tmpl(&[P::S("D-"), P::E(n)]);
    let sa = b.args(&[sa]);
    b.cls(derived).super_args = sa;
    let f_extra = b.ctor_val(derived, "extra", 1);
    let f_tag = b.field(derived, "tag", false);
    let e = b.loc(1);
    let t = b.tmpl(&[P::S("tag"), P::E(e)]);
    b.init_step(derived, InitStep::Field { field: f_tag, init: t });
    let tag = b.get_this("tag");
    let t = b.tmpl(&[P::S("Derived init "), P::E(tag)]);
    let p = b.pr(t);
    b.init_step(derived, InitStep::Block(p));
    let f_later = b.field(derived, "later", false);
    let ex = b.e(Expr::Field { this: this0, field: f_extra });
    let two = b.int(2);
    let m = b.bin(BinOp::Mul, ex, two);
    b.init_step(derived, InitStep::Field { field: f_later, init: m });
    let l = b.get_this("later");
    let t = b.tmpl(&[P::S("later="), P::E(l)]);
    let p = b.pr(t);
    b.init_step(derived, InitStep::Block(p));
    let d_over = b.reserve();
    let ds = b.sym("describe");
    let sup = b.call(Callee::Method(ds), Recv::Super { this: this0, qualifier: None }, &[]);
    let ex = b.get_this("extra");
    let t = b.tmpl(&[P::S("Derived("), P::E(sup), P::S(", "), P::E(ex), P::S(")")]);
    b.method(derived, d_over, "describe", vec![], 0, t);
    b.fun_mut(d_over).mods.override_ = true;
    // interface Shape { fun area(): Int; fun label(): String = "shape with area ${area()}" }
    let shape = b.class("Shape", ClassKind::Interface);
    b.abstract_method(shape, "area", vec![]);
    let label = b.reserve();
    let th = b.this_(0);
    let a = b.m(th, "area", &[]);
    let t = b.tmpl(&[P::S("shape with area "), P::E(a)]);
    b.method(shape, label, "label", vec![], 0, t);
    // class Square(val side: Int) : Shape { override fun area() = side * side }
    let square = b.class("Square", ClassKind::Class);
    b.cls(square).interfaces = Box::new([SuperRef::Project(shape)]);
    let ps = b.param("side", 0);
    b.cls(square).ctor_params = Box::new([ps]);
    b.cls(square).ctor_frame = 1;
    b.ctor_val(square, "side", 0);
    let ar = b.reserve();
    let (s1, s2) = (b.get_this("side"), b.get_this("side"));
    let m = b.bin(BinOp::Mul, s1, s2);
    b.method(square, ar, "area", vec![], 0, m);
    b.fun_mut(ar).mods.override_ = true;
    // class Rect(val w: Int, val h: Int) : Shape { override fun area() = w * h; override fun label() = "rect ${super<Shape>.label()}" }
    let rect = b.class("Rect", ClassKind::Class);
    b.cls(rect).interfaces = Box::new([SuperRef::Project(shape)]);
    let (pw, ph) = (b.param("w", 0), b.param("h", 1));
    b.cls(rect).ctor_params = Box::new([pw, ph]);
    b.cls(rect).ctor_frame = 2;
    b.ctor_val(rect, "w", 0);
    b.ctor_val(rect, "h", 1);
    let ar = b.reserve();
    let (w, h) = (b.get_this("w"), b.get_this("h"));
    let m = b.bin(BinOp::Mul, w, h);
    b.method(rect, ar, "area", vec![], 0, m);
    b.fun_mut(ar).mods.override_ = true;
    let lb = b.reserve();
    let ls = b.sym("label");
    let sup = b.call(Callee::Method(ls), Recv::Super { this: this0, qualifier: Some(ClassRef::Project(shape)) }, &[]);
    let t = b.tmpl(&[P::S("rect "), P::E(sup)]);
    b.method(rect, lb, "label", vec![], 0, t);
    b.fun_mut(lb).mods.override_ = true;
    // data class Point(val x: Int, val y: Int)
    let point = b.class("Point", ClassKind::Class);
    b.cls(point).data = true;
    let (px, py) = (b.param("x", 0), b.param("y", 1));
    b.cls(point).ctor_params = Box::new([px, py]);
    b.cls(point).ctor_frame = 2;
    b.ctor_val(point, "x", 0);
    b.ctor_val(point, "y", 1);
    // enum class Color(val rgb: String) { RED("f00"), GREEN("0f0"), BLUE("00f"); fun hex() = "#$rgb" }
    let color = b.class("Color", ClassKind::Enum);
    let pr_ = b.param("rgb", 0);
    b.cls(color).ctor_params = Box::new([pr_]);
    b.cls(color).ctor_frame = 1;
    b.ctor_val(color, "rgb", 0);
    let mut entries = Vec::new();
    for (name, rgb) in [("RED", "f00"), ("GREEN", "0f0"), ("BLUE", "00f")] {
        let a = b.s(rgb);
        let args = b.args(&[a]);
        let n = b.sym(name);
        entries.push(EnumEntry { name: n, args, class: None });
    }
    b.cls(color).entries = entries.into();
    let hex = b.reserve();
    let rgb = b.get_this("rgb");
    let t = b.tmpl(&[P::S("#"), P::E(rgb)]);
    b.method(color, hex, "hex", vec![], 0, t);
    // object Registry { init { println("Registry init") }; var count = 0; fun next(): Int { count++; return count } }
    let registry = b.class("Registry", ClassKind::Object);
    let p = b.pr_s("Registry init");
    b.init_step(registry, InitStep::Block(p));
    let f_count = b.field(registry, "count", true);
    let z = b.int(0);
    b.init_step(registry, InitStep::Field { field: f_count, init: z });
    let next = b.reserve();
    let target = b.prop_lv(Recv::This(this0), "count");
    let inc = b.inc(target, 1, false);
    let c = b.get_this("count");
    let r = b.ret(next, Some(c));
    let body = b.block(&[inc, r]);
    b.method(registry, next, "next", vec![], 0, body);
    // class WithCompanion { companion object { const val K = "k"; val created = make(); fun make(): String { ... } } }
    let wc = b.class("WithCompanion", ClassKind::Class);
    let comp = b.class("Companion", ClassKind::Companion);
    b.cls(wc).companion = Some(comp);
    b.cls(comp).outer = Some(wc);
    let make = b.reserve();
    let p = b.pr_s("companion init");
    let made = b.s("made");
    let r = b.ret(make, Some(made));
    let body = b.block(&[p, r]);
    b.method(comp, make, "make", vec![], 0, body);
    let f_created = b.field(comp, "created", false);
    let call = b.call(Callee::Fun(make), Recv::This(this0), &[]);
    b.init_step(comp, InitStep::Field { field: f_created, init: call });
    let k_init = b.s("k");
    let g_k = b.global("K", k_init, true);
    // class Lazy1 { val v: String by lazy { println("computing"); "lazy!" } }
    let lazy1 = b.class("Lazy1", ClassKind::Class);
    let f_v = b.field(lazy1, "v", false);
    b.prop_mut(lazy1, "v").delegated = true;
    let p = b.pr_s("computing");
    let s = b.s("lazy!");
    let body = b.block(&[p, s]);
    let lam = b.lambda(&[], 0, body);
    let lamv = b.lam(lam);
    let lz = b.top("lazy", &[lamv]);
    b.init_step(lazy1, InitStep::Delegate { field: f_v, delegate: lz });
    // class Counter { var n = 0 set(value) { println("set $value"); field = value }; val doubled get() = n * 2 }
    let counter = b.class("Counter", ClassKind::Class);
    let f_n = b.field(counter, "n", true);
    let z = b.int(0);
    b.init_step(counter, InitStep::Field { field: f_n, init: z });
    let setter = b.reserve();
    let v = b.loc(0);
    let t = b.tmpl(&[P::S("set "), P::E(v)]);
    let p = b.pr(t);
    let v = b.loc(0);
    let asg = b.e(Expr::Assign { target: LValue::Field { this: this0, field: f_n }, value: v });
    let body = b.block(&[p, asg]);
    let pv = b.param("value", 0);
    b.def(setter, "<set-n>", FunKind::Setter, vec![pv], 1, body);
    b.fun_mut(setter).owner = Some(counter);
    b.prop_mut(counter, "n").setter = Some(setter);
    let getter = b.reserve();
    let (n, two) = (b.get_this("n"), b.int(2));
    let m = b.bin(BinOp::Mul, n, two);
    b.def(getter, "<get-doubled>", FunKind::Getter, vec![], 0, m);
    b.fun_mut(getter).owner = Some(counter);
    let doubled = b.sym("doubled");
    b.add_prop(counter, Prop { name: doubled, field: None, getter: Some(getter), setter: None, delegated: false, mods: Mods::default() });
    // val TOP = "top-" + Color.BLUE.hex()
    let top = b.s("top-");
    let blue = b.e(Expr::EnumEntry { class: color, ordinal: 2 });
    let h = b.m(blue, "hex", &[]);
    let init = b.bin(BinOp::Add, top, h);
    let g_top = b.global("TOP", init, false);

    let main = b.reserve();
    // slots: d 0, shapes 1, s 2, p 3, q 4, a 5, b 6, l 7, c 8, e 9
    let mut st: Vec<ExprId> = Vec::new();
    macro_rules! pr {
        ($e:expr) => {{
            let x = $e;
            let p = b.pr(x);
            st.push(p);
        }};
    }
    let (x, three) = (b.s("x"), b.int(3));
    let d = b.call(Callee::Ctor(derived), Recv::None, &[x, three]);
    st.push(b.let_(0, d));
    let d = b.loc(0);
    pr!(b.m(d, "hello", &[]));
    let d = b.loc(0);
    pr!(b.get(d, "name"));
    let three = b.int(3);
    let sq = b.call(Callee::Ctor(square), Recv::None, &[three]);
    let (two, five) = (b.int(2), b.int(5));
    let rc = b.call(Callee::Ctor(rect), Recv::None, &[two, five]);
    let l = b.top("listOf", &[sq, rc]);
    st.push(b.let_(1, l));
    let shapes = b.loc(1);
    let s = b.loc(2);
    let lab = b.m(s, "label", &[]);
    let p = b.pr(lab);
    st.push(for_(&mut b, Binding::Slot(2), shapes, p, 0));
    let (one, two) = (b.int(1), b.int(2));
    let pt = b.call(Callee::Ctor(point), Recv::None, &[one, two]);
    st.push(b.let_(3, pt));
    let (p, five) = (b.loc(3), b.int(5));
    let copy = b.sym("copy");
    let q = b.call_named(Callee::Method(copy), Recv::Expr(p), &[(Some("y"), five)]);
    st.push(b.let_(4, q));
    pr!(b.loc(3));
    pr!(b.loc(4));
    let (one, two) = (b.int(1), b.int(2));
    let pt2 = b.call(Callee::Ctor(point), Recv::None, &[one, two]);
    let p = b.loc(3);
    pr!(b.bin(BinOp::Eq, p, pt2));
    let (p, q) = (b.loc(3), b.loc(4));
    pr!(b.bin(BinOp::Eq, p, q));
    let p = b.loc(3);
    pr!(b.m(p, "hashCode", &[]));
    let q = b.loc(4);
    st.push(b.e(Expr::Destructure { binding: Binding::Destructure(Box::new([Some(5), Some(6)])), init: q }));
    let (a, bb) = (b.loc(5), b.loc(6));
    pr!(b.tmpl(&[P::E(a), P::S(" "), P::E(bb)]));
    let green = b.e(Expr::EnumEntry { class: color, ordinal: 1 });
    pr!(b.m(green, "hex", &[]));
    let blue = b.e(Expr::EnumEntry { class: color, ordinal: 2 });
    pr!(b.get(blue, "ordinal"));
    let red = b.e(Expr::EnumEntry { class: color, ordinal: 0 });
    pr!(b.get(red, "name"));
    pr!(b.obj_get(color, "entries"));
    let rs = b.s("RED");
    let vo = b.obj_call(color, "valueOf", &[rs]);
    let red = b.e(Expr::EnumEntry { class: color, ordinal: 0 });
    pr!(b.bin(BinOp::Eq, vo, red));
    let red = b.e(Expr::EnumEntry { class: color, ordinal: 0 });
    let blue = b.e(Expr::EnumEntry { class: color, ordinal: 2 });
    pr!(b.bin(BinOp::Lt, red, blue));
    pr!(b.e(Expr::EnumEntry { class: color, ordinal: 1 }));
    st.push(b.pr_s("before registry"));
    for _ in 0..2 {
        pr!(b.obj_call(registry, "next", &[]));
    }
    pr!(b.e(Expr::Global(g_k)));
    st.push(b.pr_s("after const"));
    pr!(b.obj_get(comp, "created"));
    let l = b.call(Callee::Ctor(lazy1), Recv::None, &[]);
    st.push(b.let_(7, l));
    st.push(b.pr_s("made lazy"));
    for _ in 0..2 {
        let l = b.loc(7);
        pr!(b.get(l, "v"));
    }
    let c = b.call(Callee::Ctor(counter), Recv::None, &[]);
    st.push(b.let_(8, c));
    let c = b.loc(8);
    let target = b.prop_lv(Recv::Expr(c), "n");
    let four = b.int(4);
    st.push(b.e(Expr::Assign { target, value: four }));
    let c = b.loc(8);
    let target = b.prop_lv(Recv::Expr(c), "n");
    st.push(b.inc(target, 1, false));
    let c = b.loc(8);
    pr!(b.get(c, "doubled"));
    // val e = when (Color.RED) { Color.RED -> "r"; Color.GREEN -> "g"; Color.BLUE -> "b" }
    let subj = b.e(Expr::EnumEntry { class: color, ordinal: 0 });
    let mut brs = Vec::new();
    for (i, s) in ["r", "g", "b"].iter().enumerate() {
        let v = b.e(Expr::EnumEntry { class: color, ordinal: i as u32 });
        let body = b.s(s);
        brs.push((vec![WhenCond::Value(v)], None, body));
    }
    let w = when_(&mut b, Some(subj), None, brs, None);
    st.push(b.let_(9, w));
    pr!(b.loc(9));
    pr!(b.e(Expr::Global(g_top)));
    let body = b.block(&st);
    b.def(main, "main", FunKind::TopLevel, vec![], 10, body);
    conform("classes", include_str!("../../tests/rulesrc/conformance/lang/classes.out"), &b, main);
}

// ---------------------------------------------------------------------------------------------
// equality.kt
// ---------------------------------------------------------------------------------------------

#[test]
fn equality() {
    let mut b = B::new();
    let main = b.reserve();
    // slots: m 0, n 1, list 2
    let mut st: Vec<ExprId> = Vec::new();
    macro_rules! pr {
        ($e:expr) => {{
            let x = $e;
            let p = b.pr(x);
            st.push(p);
        }};
    }
    fn ints(b: &mut B, f: &str, xs: &[i32]) -> ExprId {
        let v: Vec<ExprId> = xs.iter().map(|&x| b.int(x)).collect();
        b.top(f, &v)
    }
    fn to(b: &mut B, k: ExprId, v: ExprId) -> ExprId {
        b.m(k, "to", &[v])
    }
    let (l1, l2) = (ints(&mut b, "listOf", &[1, 2, 3]), ints(&mut b, "listOf", &[1, 2, 3]));
    pr!(b.bin(BinOp::Eq, l1, l2));
    let (l1, l2) = (ints(&mut b, "listOf", &[1, 2]), ints(&mut b, "listOf", &[2, 1]));
    pr!(b.bin(BinOp::Eq, l1, l2));
    let (s1, s2) = (ints(&mut b, "setOf", &[1, 2]), ints(&mut b, "setOf", &[2, 1]));
    pr!(b.bin(BinOp::Eq, s1, s2));
    let (a, one, bk, two) = (b.s("a"), b.int(1), b.s("b"), b.int(2));
    let (pa, pb) = (to(&mut b, a, one), to(&mut b, bk, two));
    let m1 = b.top("mapOf", &[pa, pb]);
    let (a, one, bk, two) = (b.s("a"), b.int(1), b.s("b"), b.int(2));
    let (pb, pa) = (to(&mut b, bk, two), to(&mut b, a, one));
    let m2 = b.top("mapOf", &[pb, pa]);
    pr!(b.bin(BinOp::Eq, m1, m2));
    pr!(ints(&mut b, "setOf", &[3, 1, 3, 2]));
    // val m = mutableMapOf("x" to 1, "y" to 2); m["x"] = 10; m["z"] = 3; println(m)
    let (x, one, y, two) = (b.s("x"), b.int(1), b.s("y"), b.int(2));
    let (px, py) = (to(&mut b, x, one), to(&mut b, y, two));
    let mm = b.top("mutableMapOf", &[px, py]);
    st.push(b.let_(0, mm));
    for (k, v) in [("x", 10), ("z", 3)] {
        let (m, k, v) = (b.loc(0), b.s(k), b.int(v));
        st.push(b.e(Expr::Assign { target: LValue::Index { recv: m, index: Box::new([k]) }, value: v }));
    }
    pr!(b.loc(0));
    for k in ["y", "nope"] {
        let (m, k) = (b.loc(0), b.s(k));
        pr!(b.e(Expr::Index { recv: m, index: Box::new([k]) }));
    }
    let (bs, a2, b2) = (b.s("b"), b.s("a"), b.s("b"));
    let l = b.top("listOf", &[a2, b2]);
    pr!(b.bin(BinOp::In, bs, l));
    let four = b.int(4);
    let s = ints(&mut b, "setOf", &[1, 2]);
    pr!(b.bin(BinOp::In, four, s));
    let (x, m) = (b.s("x"), b.loc(0));
    pr!(b.bin(BinOp::In, x, m));
    let (ell, hello) = (b.s("ell"), b.s("hello"));
    pr!(b.bin(BinOp::In, ell, hello));
    let (z, hello) = (b.chr('z'), b.s("hello"));
    pr!(b.bin(BinOp::In, z, hello));
    // listOf(listOf(1), setOf("a"), mapOf(1 to null))
    let l1 = ints(&mut b, "listOf", &[1]);
    let a = b.s("a");
    let s1 = b.top("setOf", &[a]);
    let (one, n) = (b.int(1), b.null());
    let p = to(&mut b, one, n);
    let m1 = b.top("mapOf", &[p]);
    pr!(b.top("listOf", &[l1, s1, m1]));
    let (one, a) = (b.int(1), b.s("a"));
    pr!(to(&mut b, one, a));
    let (one, two, one2, two2) = (b.int(1), b.int(2), b.int(1), b.int(2));
    let (p1, p2) = (to(&mut b, one, two), to(&mut b, one2, two2));
    pr!(b.bin(BinOp::Eq, p1, p2));
    let hello = b.s("hello");
    pr!(b.m(hello, "hashCode", &[]));
    let l = ints(&mut b, "listOf", &[1, 2]);
    pr!(b.m(l, "hashCode", &[]));
    let (one, two) = (b.int(1), b.int(2));
    let p = to(&mut b, one, two);
    pr!(b.m(p, "hashCode", &[]));
    let (a, bb) = (b.s("a"), b.s("b"));
    let s = b.top("setOf", &[a, bb]);
    pr!(b.m(s, "hashCode", &[]));
    let (k, one) = (b.s("k"), b.int(1));
    let p = to(&mut b, k, one);
    let m = b.top("mapOf", &[p]);
    pr!(b.m(m, "hashCode", &[]));
    let t = b.bool(true);
    pr!(b.m(t, "hashCode", &[]));
    let l = b.long(10000000000);
    pr!(b.m(l, "hashCode", &[]));
    let d = b.dbl(1.5);
    pr!(b.m(d, "hashCode", &[]));
    let (r1, r2) = (range(&mut b, 1, 5), range(&mut b, 1, 5));
    pr!(b.bin(BinOp::Eq, r1, r2));
    let (r1, r2) = (range(&mut b, 5, 1), range(&mut b, 6, 2));
    pr!(b.bin(BinOp::Eq, r1, r2));
    let (abc, ab, c) = (b.s("abc"), b.s("ab"), b.s("c"));
    let cat = b.bin(BinOp::Add, ab, c);
    pr!(b.bin(BinOp::Eq, abc, cat));
    let n = b.null();
    st.push(b.let_(1, n));
    let (n, null) = (b.loc(1), b.null());
    pr!(b.bin(BinOp::Eq, n, null));
    let l = ints(&mut b, "listOf", &[1, 2]);
    let one = b.int(1);
    pr!(b.e(Expr::Index { recv: l, index: Box::new([one]) }));
    let (h, one) = (b.s("hello"), b.int(1));
    pr!(b.e(Expr::Index { recv: h, index: Box::new([one]) }));
    let (z, nz) = (b.dbl(0.0), b.dbl(0.0));
    let nz = b.un(UnOp::Neg, nz);
    pr!(b.bin(BinOp::Eq, z, nz));
    let z = b.dbl(0.0);
    let l1 = b.top("listOf", &[z]);
    let nz = b.dbl(0.0);
    let nz = b.un(UnOp::Neg, nz);
    let l2 = b.top("listOf", &[nz]);
    pr!(b.bin(BinOp::Eq, l1, l2));
    let (a, c) = (b.dbl(0.0), b.dbl(0.0));
    let nan1 = b.bin(BinOp::Div, a, c);
    let (a, c) = (b.dbl(0.0), b.dbl(0.0));
    let nan2 = b.bin(BinOp::Div, a, c);
    let (l1, l2) = (b.top("listOf", &[nan1]), b.top("listOf", &[nan2]));
    pr!(b.bin(BinOp::Eq, l1, l2));
    let (a, c) = (b.s("a"), b.s("c"));
    pr!(b.m(a, "compareTo", &[c]));
    let (x, y) = (b.int(3), b.int(5));
    pr!(b.m(x, "compareTo", &[y]));
    let (x, y) = (b.chr('a'), b.chr('d'));
    pr!(b.m(x, "compareTo", &[y]));
    // val list = mutableListOf(1); list += 2; list[0] = 5; list[1]++; println(list)
    let l = ints(&mut b, "mutableListOf", &[1]);
    st.push(b.let_(2, l));
    let two = b.int(2);
    st.push(b.e(Expr::AugAssign { target: lv(2), op: BinOp::Add, value: two, mode: AugMode::Mutate }));
    let (l, z, five) = (b.loc(2), b.int(0), b.int(5));
    st.push(b.e(Expr::Assign { target: LValue::Index { recv: l, index: Box::new([z]) }, value: five }));
    let (l, one) = (b.loc(2), b.int(1));
    st.push(b.inc(LValue::Index { recv: l, index: Box::new([one]) }, 1, false));
    pr!(b.loc(2));
    let s = b.s("h\u{e9}llo\u{1F600}");
    pr!(b.get(s, "length"));
    let (s, z) = (b.s("\u{1F600}"), b.int(0));
    let i = b.e(Expr::Index { recv: s, index: Box::new([z]) });
    let hi = b.unit_char(0xD83D);
    pr!(b.bin(BinOp::Eq, i, hi));
    // "${"😀"[1]}" == "\uDE00": an IR string literal is UTF-8 (`Program::syms`), so a
    // lone surrogate literal is written as a template of its Char.
    let (s, one) = (b.s("\u{1F600}"), b.int(1));
    let i = b.e(Expr::Index { recv: s, index: Box::new([one]) });
    let lhs = b.tmpl(&[P::E(i)]);
    let lo = b.unit_char(0xDE00);
    let rhs = b.tmpl(&[P::E(lo)]);
    pr!(b.bin(BinOp::Eq, lhs, rhs));
    let body = b.block(&st);
    b.def(main, "main", FunKind::TopLevel, vec![], 3, body);
    conform("equality", include_str!("../../tests/rulesrc/conformance/lang/equality.out"), &b, main);
}

// ---------------------------------------------------------------------------------------------
// nullsafety.kt
// ---------------------------------------------------------------------------------------------

#[test]
fn nullsafety() {
    let mut b = B::new();
    // class Node(val value: Int, val next: Node?)
    let node = b.class("Node", ClassKind::Class);
    let (pv, pn) = (b.param("value", 0), b.param("next", 1));
    b.cls(node).ctor_params = Box::new([pv, pn]);
    b.cls(node).ctor_frame = 2;
    b.ctor_val(node, "value", 0);
    b.ctor_val(node, "next", 1);
    // fun len(s: String?): Int = s?.length ?: -1
    let len = b.reserve();
    let s = b.loc(0);
    let sl = b.safe_get(s, "length");
    let m1 = b.int(-1);
    let body = b.elvis(sl, m1);
    let ps = b.param("s", 0);
    b.def(len, "len", FunKind::TopLevel, vec![ps], 1, body);
    // fun sumUntilNull / skipNulls (slots: xs 0, s 1, x 2, v 3)
    let sum_fun = |b: &mut B, name: &str, brk: bool| -> FunId {
        let f = b.reserve();
        let z = b.int(0);
        let ds = b.let_(1, z);
        let x = b.loc(2);
        let jump = if brk { b.e(Expr::Break(LoopRef { owner: f, id: 0 })) } else { b.e(Expr::Continue(LoopRef { owner: f, id: 0 })) };
        let el = b.elvis(x, jump);
        let dv = b.let_(3, el);
        let v = b.loc(3);
        let add = b.aug(lv(1), BinOp::Add, v);
        let body = b.block(&[dv, add]);
        let xs = b.loc(0);
        let fl = for_(b, Binding::Slot(2), xs, body, 0);
        let s = b.loc(1);
        let r = b.ret(f, Some(s));
        let body = b.block(&[ds, fl, r]);
        let px = b.param("xs", 0);
        b.def(f, name, FunKind::TopLevel, vec![px], 4, body);
        f
    };
    let sum_until_null = sum_fun(&mut b, "sumUntilNull", true);
    let skip_nulls = sum_fun(&mut b, "skipNulls", false);
    // fun firstOrMinus(xs: List<String?>): String  (slots: xs 0, x 1, v 2)
    let first_or_minus = b.reserve();
    {
        let x = b.loc(1);
        let fnull = b.s("found null");
        let r = b.ret(first_or_minus, Some(fnull));
        let el = b.elvis(x, r);
        let dv = b.let_(2, el);
        let v = b.loc(2);
        let p = b.pr(v);
        let body = b.block(&[dv, p]);
        let xs = b.loc(0);
        let fl = for_(&mut b, Binding::Slot(1), xs, body, 0);
        let none = b.s("none");
        let r = b.ret(first_or_minus, Some(none));
        let body = b.block(&[fl, r]);
        let px = b.param("xs", 0);
        b.def(first_or_minus, "firstOrMinus", FunKind::TopLevel, vec![px], 3, body);
    }
    let main = b.reserve();
    // slots: n 0, any 1, maybe 2, none 3
    let mut st: Vec<ExprId> = Vec::new();
    macro_rules! pr {
        ($e:expr) => {{
            let x = $e;
            let p = b.pr(x);
            st.push(p);
        }};
    }
    let (two, n) = (b.int(2), b.null());
    let inner = b.call(Callee::Ctor(node), Recv::None, &[two, n]);
    let one = b.int(1);
    let outer = b.call(Callee::Ctor(node), Recv::None, &[one, inner]);
    st.push(b.let_(0, outer));
    let n = b.loc(0);
    let nx = b.get(n, "next");
    pr!(b.safe_get(nx, "value"));
    let n = b.loc(0);
    let nx = b.get(n, "next");
    let nn = b.safe_get(nx, "next");
    pr!(b.safe_get(nn, "value"));
    let n = b.loc(0);
    let nx = b.get(n, "next");
    let nn = b.safe_get(nx, "next");
    let v = b.safe_get(nn, "value");
    let z = b.int(0);
    pr!(b.elvis(v, z));
    let abc = b.s("abc");
    pr!(b.f(len, &[abc]));
    let n = b.null();
    pr!(b.f(len, &[n]));
    let xs = [b.int(1), b.int(2), b.null(), b.int(4)];
    let l = b.top("listOf", &xs);
    pr!(b.f(sum_until_null, &[l]));
    let xs = [b.int(1), b.null(), b.int(3)];
    let l = b.top("listOf", &xs);
    pr!(b.f(skip_nulls, &[l]));
    let xs = [b.s("a"), b.null(), b.s("b")];
    let l = b.top("listOf", &xs);
    pr!(b.f(first_or_minus, &[l]));
    let s = b.s("str");
    st.push(b.let_(1, s));
    let a = b.loc(1);
    let it = int_ty(&mut b);
    pr!(b.e(Expr::As { e: a, ty: it, safe: true }));
    let a = b.loc(1);
    let stt = str_ty(&mut b, false);
    let c = b.e(Expr::As { e: a, ty: stt, safe: true });
    let no = b.s("no");
    pr!(b.elvis(c, no));
    let a = b.loc(1);
    pr!(b.e(Expr::Is { e: a, ty: stt, negated: false }));
    let a = b.loc(1);
    pr!(b.e(Expr::Is { e: a, ty: it, negated: true }));
    let x = b.s("x");
    st.push(b.let_(2, x));
    let m = b.loc(2);
    pr!(b.e(Expr::NotNull(m)));
    let mk_let = |b: &mut B| {
        let it = b.loc(0);
        let t = b.tmpl(&[P::S("got "), P::E(it)]);
        let lam = b.lambda(&["it"], 1, t);
        b.lam(lam)
    };
    let (m, lamv) = (b.loc(2), mk_let(&mut b));
    pr!(b.safe_m(m, "let", &[lamv]));
    let n = b.null();
    st.push(b.let_(3, n));
    let (m, lamv) = (b.loc(3), mk_let(&mut b));
    pr!(b.safe_m(m, "let", &[lamv]));
    let n = b.loc(0);
    let nx = b.get(n, "next");
    let nn = b.e(Expr::NotNull(nx));
    pr!(b.get(nn, "value"));
    let none = b.loc(3);
    let sn = str_ty(&mut b, true);
    pr!(b.e(Expr::As { e: none, ty: sn, safe: false }));
    let body = b.block(&st);
    b.def(main, "main", FunKind::TopLevel, vec![], 4, body);
    conform("nullsafety", include_str!("../../tests/rulesrc/conformance/lang/nullsafety.out"), &b, main);
}

// ---------------------------------------------------------------------------------------------
// stops.kt
// ---------------------------------------------------------------------------------------------

#[test]
fn stops() {
    let mut b = B::new();
    // class Holder { lateinit var s: String }
    let holder = b.class("Holder", ClassKind::Class);
    let sname = b.sym("s");
    b.cls(holder).fields = Box::new([Field { name: sname, mutable: true, lateinit: true }]);
    b.add_prop(holder, Prop { name: sname, field: Some(0), getter: None, setter: None, delegated: false, mods: Mods::default() });
    // enum class Color { RED }
    let color = b.class("Color", ClassKind::Enum);
    let red = b.sym("RED");
    b.cls(color).entries = Box::new([EnumEntry { name: red, args: Box::new([]), class: None }]);
    let fun1 = |b: &mut B, name: &str, params: &[&str], body: &dyn Fn(&mut B) -> ExprId| -> FunId {
        let f = b.reserve();
        let e = body(b);
        let ps: Vec<Param> = params.iter().enumerate().map(|(i, n)| b.param(n, i as u16)).collect();
        b.def(f, name, FunKind::TopLevel, ps, params.len() as u16, e);
        f
    };
    let npe = fun1(&mut b, "npe", &["s"], &|b| {
        let s = b.loc(0);
        b.e(Expr::NotNull(s))
    });
    let cce = fun1(&mut b, "cce", &["a"], &|b| {
        let a = b.loc(0);
        let t = str_ty(b, false);
        b.e(Expr::As { e: a, ty: t, safe: false })
    });
    let null_cast = fun1(&mut b, "nullCast", &["a"], &|b| {
        let a = b.loc(0);
        let t = str_ty(b, false);
        b.e(Expr::As { e: a, ty: t, safe: false })
    });
    let idx = fun1(&mut b, "idx", &["xs"], &|b| {
        let (xs, five) = (b.loc(0), b.int(5));
        b.e(Expr::Index { recv: xs, index: Box::new([five]) })
    });
    let div = fun1(&mut b, "div", &["a", "b"], &|b| {
        let (x, y) = (b.loc(0), b.loc(1));
        b.bin(BinOp::Div, x, y)
    });
    let rem = fun1(&mut b, "rem", &["a", "b"], &|b| {
        let (x, y) = (b.loc(0), b.loc(1));
        b.bin(BinOp::Rem, x, y)
    });
    let str_ = fun1(&mut b, "str", &["s"], &|b| {
        let (s, ten) = (b.loc(0), b.int(10));
        b.e(Expr::Index { recv: s, index: Box::new([ten]) })
    });
    let thrown = fun1(&mut b, "thrown", &[], &|b| {
        let m = b.s("boom");
        let ex = b.top("IllegalStateException", &[m]);
        b.e(Expr::Throw(ex))
    });
    let lateinit_read = fun1(&mut b, "lateinitRead", &[], &|b| {
        let h = b.call(Callee::Ctor(holder), Recv::None, &[]);
        b.get(h, "s")
    });
    let enum_value = fun1(&mut b, "enumValue", &[], &|b| {
        let p = b.s("PURPLE");
        b.obj_call(color, "valueOf", &[p])
    });
    let null_member = fun1(&mut b, "nullMember", &["s"], &|b| {
        let s = b.loc(0);
        let nn = b.e(Expr::NotNull(s));
        b.get(nn, "length")
    });
    let p = &b.p;
    let cases: Vec<(FunId, Vec<Value>)> = vec![
        (npe, vec![Value::Null]),
        (cce, vec![Value::Int(1)]),
        (null_cast, vec![Value::Null]),
        (idx, vec![Value::mutable_list(vec![Value::Int(1), Value::Int(2)])]),
        (div, vec![Value::Int(1), Value::Int(0)]),
        (rem, vec![Value::Long(1), Value::Long(0)]),
        (str_, vec![Value::str("short")]),
        (thrown, vec![]),
        (lateinit_read, vec![]),
        (enum_value, vec![]),
        (null_member, vec![Value::Null]),
    ];
    let want: Vec<&str> = include_str!("../../tests/rulesrc/conformance/lang/stops.out").lines().collect();
    assert_eq!(want.len(), cases.len());
    for ((f, args), w) in cases.into_iter().zip(want) {
        let mut i = Interp::new(p, ApiGen::V2, None).with_table(table());
        let r = i.call_fun(f, [None, None], &args);
        let stop = Interp::into_stop(r.err().unwrap_or_else(|| panic!("{}: no stop, the JVM threw {w}", p.sym(p.funs[f as usize].name))));
        assert_eq!(stop.kind, StopKind::Exception(match w {
            "NullPointerException" => "NullPointerException",
            "ClassCastException" => "ClassCastException",
            "IndexOutOfBoundsException" => "IndexOutOfBoundsException",
            "ArithmeticException" => "ArithmeticException",
            "StringIndexOutOfBoundsException" => "StringIndexOutOfBoundsException",
            "IllegalStateException" => "IllegalStateException",
            "UninitializedPropertyAccessException" => "UninitializedPropertyAccessException",
            "IllegalArgumentException" => "IllegalArgumentException",
            other => panic!("unexpected {other}"),
        }), "{}: {}", p.sym(p.funs[f as usize].name), stop.message());
        assert!(stop.at.is_some(), "a stop names its place");
    }
}
