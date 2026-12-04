package cases.more

fun j1() { for (i in 1..2) { return } ; while (true) { break; } }
fun j2() { for (i in 1..2) { val x = 1; ; return } }
fun j3() { a@ for (i in 1..2) { val f = { continue@a }; break } }
fun j4() { a@ for (i in 1..2) { class X { fun g() { continue@a } }; break } }
fun j5() { for (i in 1..2) { fun g() { for (j in 1..2) break }; return } }
fun j6() { for (i in 1..2) { val x = try { 1 } catch (e: Exception) { return }; return } }
fun j7() { do { if (x) continue } while (true); do continue while (true) }
fun j9() { for (i in 1..2) @Ann { return } }
fun j10() { for (i in 1..2) l@ { return } }
fun j11() { while (true) if (x) break else continue }
fun j12() { while (true) (break) }
fun j13() { while (true) { return x ?: y ?: break } }
fun j14() { while (true) { return x ?: break as Nothing } }
fun j16() { while (true) { return@j16 x ?: break } }
fun j17() { while (true) { return } ; while (true) { return 1 } }
fun j18() { for (i in 1..2) { continue; } }
fun j19() { outer@ for (i in 1..2) { for (j in 1..2) { continue@outer } } }
fun j20() { outer@ for (i in 1..2) { break; for (j in 1..2) { continue@outer } } }
fun j21() { a@ while (true) { b@ while (true) { continue@a; } } }
fun j22() { a@ while (true) { continue@a } }
fun j23() { a@ while (true) continue@a }
fun j24() { while (true) { return x ?: break + 1 } }
fun j25() { while (true) { return x ?: return } }
fun j26() { while (true) { return x?: continue@j26 } }
fun j27() { while (true) { return x ?:
    break } }
fun j28() { for (i in 1..2) { x ?: return; return } }
fun j29() { for (i in 1..2) { x ?: return; break } }
fun j30() { for (i in 1..2) { val a = b ?: throw E(); return } }
fun j31() { for (i in 1..2) { return; return; return } }
fun j32() { for (i in 1..2) { return x ?: break; return } }
fun j33() { for (i in 1..2) { run { return x ?: break }; run { return }; return } }
fun j34() { for (i in 1..2) { run { run { break }; return }; return } }
fun j35() { for (i in 1..2) { run { run { return x ?: continue }; return }; return } }
fun j36() { for (i in 1..2) { if (a) { if (b) return 1; return 2 }; return 3 } }
fun j37() { for (i in 1..2) { if (a) { if (b) break; return 2 }; return 3 } }
fun j38() { for (i in 1..2) { foo(if (b) break else 1, return 2); return 3 } }
fun j39() { for (i in 1..2) { val l = { a: Int -> return@l }; return 3 } }
fun j40() { for (i in 1..2) { /** kdoc */ return } }
fun j41() { for (i in 1..2) { // c
    return } }
fun j42() { a@ for (i in 1..2) { /** continue@a */ break } }
fun j43() { a@ for (i in 1..2) { "continue@a"; break } }
fun j44() { for (i in 1..2) { when (x) { 1 -> break; else -> continue } } }
fun j45() { for (i in 1..2) { try { return } finally { } } }
fun j46() { for (i in 1..2) { return@j46 } }
fun j47() { for (i in 1..2) { throw return } }
fun j48() { for ((a, b) in list) { return } }
fun j49() { for (i in 1..2) { for (j in 1..2) { for (k in 1..2) { break } ; continue }; return } }
fun j50() { while (true) { do { break } while (false); return } }
fun j51() { x@ y@ while (true) { if (a) continue@y; break } }
fun j52() { x@ y@ while (true) { if (a) continue@x; break } }
fun j53() { val r = x@ while (true) { if (a) continue@x; break } }
fun j54() { foo(x@ while (true) { if (a) continue@x; break }) }
fun j55() { x@ while (true) { if (a) continue@x else break; break } }
fun j56() { x@ while (true) { break; if (a) continue@x } }
fun j57() { x@ while (true) { if (a) break; if (b) continue@x; return } }
fun j58() { x@ while (true) { if (b) continue; return } }
