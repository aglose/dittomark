package own.shapes

class Item(val n: Int, val name: String?)
class Holder(val items: List<Int>?, val text: String?, val inner: Holder?, var mutable: List<Int>?)
class Mine { fun isEmpty() = true; val size = 0 }

fun a1(x: List<Int>?) = (x == null) || x.isEmpty()
fun a2(x: List<Int>?) = x == null || (x.isEmpty())
fun a3(x: List<Int>?) = (x == null || x.isEmpty())
fun a4(x: List<Int>?, y: Boolean) = x == null || x.isEmpty() && y
fun a5(x: List<Int>?, y: Boolean) = y || x == null || x.isEmpty()
fun a6(x: List<Int>?, y: Boolean) = x == null || x.isEmpty() || y
fun a7(x: List<Int>?) = x == null ||
    x.isEmpty()
fun a8(x: List<Int>?) = x == null || x.count { it > 1 } == 0
fun a9(x: List<Int>?) = x == null || x.count({ it > 1 }) == 0
fun a10(x: List<Int>?) = x == null || x.count() == 0L
fun a11(x: List<Int>?) = x == null || x.size == 1
fun a12(x: List<Int>?) = x == null || x.size != 0
fun a13(x: List<Int>?) = x != null || x.isEmpty()
fun a14(x: List<Int>?) = x == null || x?.isEmpty() == true
fun a15(x: List<Int>?) = x == null || !x.isEmpty()
fun a16(x: List<Int>?) = x == null || x.length == 0
fun a17(x: String?) = x == null || x.size == 0
fun a18(x: String?) = x == null || x.length == 0
fun a19(x: String?) = x == null || "" == x
fun a20(x: CharSequence?) = x == null || x.isEmpty()
fun a21(x: CharSequence?) = x == null || x.length == 0
fun a22(x: CharSequence?) = x == null || x == ""
fun a23(x: Iterable<Int>?) = x == null || x.count() == 0
fun a24(x: ArrayList<Int>?) = x == null || x.isEmpty()
fun a25(x: ArrayList<Int>?) = x == null || x.size == 0
fun a26(x: IntArray?) = x == null || x.isEmpty()
fun a27(x: Array<String>?) = x == null || x.isEmpty()
fun a28(x: Array<String>?) = x == null || x.size == 0
fun a29(x: Sequence<Int>?) = x == null || x.count() == 0
fun a30(x: Mine?) = x == null || x.isEmpty()
fun a31(x: Mine?) = x == null || x.size == 0
fun a32(x: Mine?) = x == null || x.anything == 0
fun a33(x: Item?) = x == null || x.n == 0
fun a34(x: Item?) = x == null || x.n() == 0
fun a35(x: List<Int>?) = x == null || x.lastIndex == 0
fun a36(x: String?) = x == null || x.lastIndex == 0
fun a37(x: Int?) = x == null || x.hashCode == 0
fun a38(x: Any?) = x == null || x.size == 0
fun a39(x: String?) = x == null || x.isBlank()
fun a40(x: List<Int>?) = x == null || x.isNotEmpty()
fun a41(x: List<Int>?) = null == x || x.isEmpty()
fun a42(x: List<Int>?) = null == x || null == x.size
fun a43(x: List<Int>?, y: List<Int>?) = x == null || y.orEmpty().isEmpty()
fun a44(x: List<Int>?, y: List<Int>?) = x == null || y == null
fun a45(x: List<Int>?) = x == null || x.size == 0 || x.isEmpty()
fun a46(x: List<Int>?) = x == null || x.isEmpty() || x.size == 0

fun <T : List<Int>?> g1(x: T) = x == null || x.isEmpty()
fun <T> g2(x: T?) = x == null || x.hashCode() == 0
fun <T : Collection<Int>> g3(x: T?) = x == null || x.isEmpty()

typealias Ints = List<Int>
typealias Str = String
fun t1(x: Ints?) = x == null || x.isEmpty()
fun t2(x: Str?) = x == null || x.isEmpty()

fun q1(h: Holder) = h.items == null || h.items.isEmpty()
fun q2(h: Holder) = h.text == null || h.text.length == 0
fun q3(h: Holder) = h.inner?.items == null || h.inner?.items.isEmpty()
fun q4(h: Holder) = h.inner?.items == null || h.inner.items.isEmpty()
fun q5(h: Holder) = h.mutable == null || h.mutable.isEmpty()
fun q6(h: Holder) = h.mutable == null || h.mutable?.isEmpty() == true
fun q7(h: Holder?) = h?.items == null || h?.items.isEmpty()
fun Holder.q8() = this.items == null || this.items.isEmpty()
fun Holder.q9() = items == null || items.isEmpty()
fun Holder.q10() = this.items == null || items.isEmpty()
fun q11(h: Holder) = h.items == null || h .items.isEmpty()
fun q12(h: Holder) = h.items == null || h.items!!.isEmpty()
fun q13(h: Holder) = h.items.orEmpty() == null || h.items.orEmpty().isEmpty()
fun q14(h: Holder) = h.inner!!.items == null || h.inner!!.items.isEmpty()

var topVar: List<Int>? = null
val topVal: List<Int>? = null
val topStr: String? = null
fun top1() = topVar == null || topVar.isEmpty()
fun top2() = topVal == null || topVal.isEmpty()
fun top3() = topStr == null || topStr.isEmpty()

class Member {
    var v: List<Int>? = null
    val w: List<Int>? = null
    private val p: String? = null
    fun m1() = v == null || v.isEmpty()
    fun m2() = w == null || w.isEmpty()
    fun m3() = p == null || p.length == 0
    fun m4() = this.w == null || this.w.isEmpty()
    fun m5() = this.v == null || v.isEmpty()
}

fun s1(x: List<Int>?) {
    if (x != null) {
        if (x == null || x.isEmpty()) return
    }
}
fun s2(x: List<Int>?) {
    if (x == null) return
    if (x == null || x.isEmpty()) return
}
fun s3(x: List<Int>?) {
    val y = x ?: return
    if (x == null || x.isEmpty()) return
}
fun s4(x: List<Int>?) {
    if (x == null || x.isEmpty()) return
    if (x == null || x.isEmpty()) return
}
fun s5(x: List<Int>?) {
    requireNotNull(x)
    if (x == null || x.isEmpty()) return
}
fun s6(vararg xs: List<Int>?) {
    for (x in xs) {
        if (x == null || x.isEmpty()) continue
    }
}
fun s7(xs: List<List<Int>?>) {
    xs.forEach { x -> if (x == null || x.isEmpty()) return@forEach }
    xs.forEach { if (it == null || it.isEmpty()) return@forEach }
    xs.filter { it == null || it.size == 0 }
    xs.map { x -> x == null || x.count() == 0 }
}
fun s8(x: List<Int>?): Boolean {
    val ok = when {
        x == null || x.isEmpty() -> true
        else -> false
    }
    return x == null || x.isEmpty()
}
fun s9(x: List<Int>?) {
    var y = x
    if (y == null || y.isEmpty()) return
    y = null
    val z: List<Int>? = x
    if (z == null || z.isEmpty()) return
}
fun s10() {
    val x: List<Int>? = listOf(1)
    if (x == null || x.isEmpty()) return
    var v: String? = readLine()
    if (v == null || v.isEmpty()) return
}

@Suppress("UseIsNullOrEmpty")
fun sup1(x: List<Int>?) = x == null || x.isEmpty()

class Sup {
    @Suppress("UseIsNullOrEmpty")
    fun m(x: List<Int>?) = x == null || x.isEmpty()
    fun n(x: List<Int>?) = x == null || x.isEmpty()
}

fun j1() = System.getProperty("a") == null || System.getProperty("a").isEmpty()
fun j2() = java.io.File.separator == null || java.io.File.separator.isEmpty()
fun j3() = java.io.File.pathSeparator == null || java.io.File.pathSeparator.length == 0
fun j4() = java.io.File.separatorChar == null
fun j5(f: java.io.File) = f.name == null || f.name.isEmpty()
fun j6(f: java.io.File) = f.list() == null || f.list().isEmpty()
fun j7(f: java.io.File) = f.parent == null || f.parent == ""
fun j8(m: java.util.Map<String, String>?) = m == null || m.isEmpty()
fun j9(m: java.util.List<String>?) = m == null || m.isEmpty()
fun j10(m: java.util.ArrayList<String>?) = m == null || m.isEmpty()
fun j11(m: java.util.HashMap<String, String>?) = m == null || m.size == 0
