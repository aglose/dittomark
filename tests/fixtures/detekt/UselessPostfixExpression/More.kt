package cases.more

fun u1(): Int { var i = 0; return i++ /* c */ }
fun u2(): Int { var i = 0; return (i++).toInt() }
fun u3(): Int { var i = 0; return foo[i++] }
fun u4(): Any { var i = 0; return i++ to i-- }
fun u5(): Int { var i = 0; return "${i++}".length }
fun u6() { var i = 0; i = i++; ; i = i-- }
fun u7() { var i = 0; i = i++ ?: i++ }
fun u9() { var i = 0; i = i ++ }
fun u10() { var i = 0; i  =  `i`++ }
fun u11() { var i = 0; i.x = i.x++ ; i . x = i.x++ }
fun u12(): Int { val i = object { var j = 0 }; return j++ }
fun u13(): Int = run { var k = 0; return k++ }
val u14 = fun(): Int { var k = 0; return k++ }
fun u15(): Int { var i = 0; return i++!! }
fun u16(): Int { var i = 0; return i!!++ }
fun u17(): Int { var i = 0; i = i!!++ ; return 0 }
class U18 { var p = 0; val g: Int get() = run { return p++ } }
class U19 { var p = 0; val g: Int get() { return this.p++ } }
class U20(var p: Int) { init { val x = { return@x p++ } } ; val y = { return@y q++ } }
fun u21(): Int { var i = 0; return@u21 i++ }
fun u22(): Int { var i = 0; return i++
}
fun u23() { var i = 0; i = i++ + i++ + i++ }
fun u24() { var i = 0; i = (i++ + 1) }
fun u25(): Int { var i = 0; return try { i++ } finally { } }
fun u26(): Int { var i = 0; return l@ i++ }
fun u28(): Int { var i = 0; return i++ as Int }
fun u29(): Int { var i = 0; return i++ is Int }
fun u30(): Int { var i = 0; return i++ in 1..2 }
fun u31(): Int { var i = 0; return i++[0] }
fun u32(): Int { var i = 0; return i++() }
fun u33(): Int { var i = 0; return i++ { } }
fun u34(): Int { var i = 0; return i++::class }
fun u35(): Int { var i = 0; return i++?.foo }
fun u36(): Int { var i = 0; return ++i }
fun u37(): Int { var i = 0; return -i++ }
fun u38() { var i = 0; i = i++[0]; i = i++.x; i = i++!!; i = i++ as Int }
fun u39() { var i = 0; var j = 0; j = i++; i = j++; i -= i--; i *= i++ }
fun u40() { var i = 0; if (i == i++) { } ; while (i < i++) { } ; val b = i != i-- ; foo(i + i++) }
fun u41() { var i = 0; val x = i === i++ ; val y = i in i++ ; val z = i ?: i++ ; val w = i && i++ ; val v = i until i++ }
fun u42(): Int { return unknown++ }
fun u43(unknown: Int): Int { return unknown++ }
fun u44(): Int { for (v in 1..2) { }; val (d1, d2) = 1 to 2; try { } catch (e: Exception) { }; return v++ + d1++ + e++ }
fun u45(): Int { var x = 0; val f = { x: Int -> 1 }; return x++ }
class U46 { var p = 0; fun f(): Int { val o = object { val g: Int get() { return p++ } }; return 0 } }
class U47 { var p = 0; init { fun f(): Int { return p++ } } }
class U48 { var p = 0; init { run { return@run p++ } }; constructor() { run { return@run p++ } } }
class U49 { var p = 0; val l = run { val q = 1; return@run q++ } }
class U50 { val p get() = 0; val g: Int get() { return p++ } }
class U51 { val g: Int get() { return later++ }; var later = 0 }
class U52 { companion object { var cp = 0 }; val g: Int get() { return cp++ } }
class U53 { var p = 0; object O { val g: Int get() { return p++ } } }
class U54 { var p = 0; interface I { val g: Int get() { return p++ } }; val g: Int get() { return p++ } }
class U55(p: Int, val q: Int, var r: Int, vararg val s: Int, private var t: Int) { val g: Int get() { return p++ + q++ + r++ + s++ + t++ } }
class U56 { var `a b` = 0; var c = 0; val g: Int get() { return `a b`++ + `c`++ } }
