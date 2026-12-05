package p5

fun foo(): String? = null
fun use(a: Any?) {}
fun cond(): Boolean = true

class Fin(val v: String?, var w: String?, val o: Fin?) {
    val g: String? get() = foo()
    val d: String? by lazy { foo() }
    private val pv: String? = foo()
    internal val iv: String? = foo()
    lateinit var li: String

    fun m1() { if (v != null) v!! }
    fun m2() { if (this.v != null) v!! }
    fun m3() { if (v != null) this.v!! }
    fun m4() { if (w != null) w!! }
    fun m5() { if (g != null) g!! }
    fun m6() { if (d != null) d!! }
    fun m7() { if (pv != null) pv!! }
    fun m8() { if (o != null && o.v != null) o.v!! }
    fun m9() { if (o?.v != null) o!! }
    fun m10() { if (o?.v != null) o.v!! }
    fun m11() { if (o?.o?.v != null) o.o!! }
    fun m12(other: Fin) { if (other.v != null) other.v!! }
    fun m13(other: Fin) { if (other.v != null) v!! }
    fun m14(other: Fin?) { if (other?.v != null) other!! }
    fun m15() { if (iv != null) iv!! }
}

open class Op(open val ov: String?, val fv: String?) {
    fun m1() { if (ov != null) ov!! }
    fun m2() { if (fv != null) fv!! }
}

class Sub(override val ov: String?) : Op(ov, null) {
    fun m3() { if (ov != null) ov!! }
    fun m4(s: Sub) { if (s.ov != null) s.ov!! }
    fun m5(s: Op) { if (s.ov != null) s.ov!! }
    fun m6(s: Op) { if (s.fv != null) s.fv!! }
}

interface Itf { val iv: String? }
class Impl(override val iv: String?) : Itf
fun b1(i: Itf) { if (i.iv != null) i.iv!! }
fun b2(i: Impl) { if (i.iv != null) i.iv!! }

object Obj {
    val ov: String? = foo()
    var ow: String? = foo()
    fun m() { if (ov != null) ov!! }
}
fun b3() { if (Obj.ov != null) Obj.ov!! }
fun b4() { if (Obj.ow != null) Obj.ow!! }

class Comp {
    companion object {
        val cv: String? = foo()
    }
    fun m() { if (cv != null) cv!! }
    fun m2() { if (Comp.cv != null) cv!! }
    fun m3() { if (cv != null) Comp.cv!! }
    fun m4() { if (Companion.cv != null) Comp.cv!! }
}

val topV: String? = foo()
var topW: String? = foo()
val topG: String? get() = foo()
fun b5() { if (topV != null) topV!! }
fun b6() { if (topW != null) topW!! }
fun b7() { if (topG != null) topG!! }
fun b8() { if (p5.topV != null) topV!! }

fun b9(p: Pair<String?, Int?>) { if (p.first != null) p.first!! }
fun b10(e: Exception) { if (e.message != null) e.message!! }
fun b11(l: List<String?>) { if (l[0] != null) l[0]!! }
fun b12(f: Fin) { if (f.o != null && f.o.o != null && f.o.o.v != null) f.o.o.v!! }
fun b13() { val f = Fin(null, null, null); if (f.v != null) f.v!! }
fun b14() { var f = Fin(null, null, null); if (f.v != null) f.v!! }
fun b15() { var f = Fin(null, null, null); if (f.v != null) { f = Fin(null, null, null); f.v!! } }
fun b16(f: Fin?) { if (f?.w != null) f!! }
fun Fin.b17() { if (v != null) v!! }
fun Fin.b18() { if (this.v != null) v!! }
fun Fin?.b19() { if (this != null) this!! }
fun Fin?.b20() { if (this?.v != null) this!! }
fun b21(f: Fin) { with(f) { if (v != null) v!! } }
fun b22(f: Fin) { with(f) { if (v != null) f.v!! } }
fun b23(f: Fin) { f.apply { if (v != null) this.v!! } }
fun b24(l: List<Fin>) { l.forEach { if (it.v != null) it.v!! } }
fun b25(l: List<Fin>) { for (f in l) { if (f.v != null) f.v!! } }
fun b26(f: Fin) { val (a, b) = f.v to f.w; if (a != null) a!! }
fun b27() { try { foo() } catch (e: Exception) { if (e.message != null) e!! } }
