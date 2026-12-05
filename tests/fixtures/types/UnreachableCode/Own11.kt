package p11

fun foo(): String? = null
fun use(a: Any?) {}
fun cond(): Boolean = true
fun bar(): Int = 1
fun never(): Nothing = throw IllegalStateException()
fun <T> T.also2(f: (T) -> Unit): T = this
inline fun <T> T.also3(f: (T) -> Unit): T = this
fun <T> List<T>.each(f: (T) -> Unit) {}
fun <T> same(x: T, f: (T) -> Unit) {}

fun t21() {
    var v: String? = foo()
    v = "a"
    try { v = "b" } catch (e: Exception) { v!! }
}

fun t22() {
    var v: String? = foo()
    v = "a"
    try { v = "b" } finally { v!! }
}

fun t23() {
    var v: String? = foo()
    v = "a"
    try { bar() } catch (e: Exception) { v!! }
}

fun t24() {
    var v: String? = foo()
    v = "a"
    try { bar() } catch (e: Exception) { v = "b" } catch (e: Error) { v!! }
}

fun t25() {
    var v: String? = foo()
    v = "a"
    try { v = "b" } catch (e: Exception) { bar() }
    v!!
}

fun r1() {
    var v: String? = foo()
    run { v = "a" }
    v!!
}

fun r2(x: String) {
    var v: String? = foo()
    x.also { v = "a" }
    v!!
}

fun r3() {
    var v: String? = foo()
    v = "a"
    run { v = "b" }
    v!!
}

fun r4() {
    var v: String? = foo()
    v = "a"
    run { v = foo() }
    v!!
}

fun r5() {
    var v: String? = foo()
    v = "a"
    run { if (cond()) v = "b" }
    v!!
}

fun r6(l: List<Int>) {
    var v: String? = foo()
    v = "a"
    l.forEach { v = "b" }
    v!!
}

fun r7() {
    var v: String? = foo()
    run {
        v = "a"
        v!!
    }
}

fun r8() {
    val v: String?
    run { v = "a" }
    v!!
}

fun q1(x: String?) {
    if (x != null) x.let { it!! }
}

fun q2(x: String?) {
    x?.takeIf { it!!.isEmpty() }
}

fun q3(x: String?) {
    x?.also2 { it!! }
}

fun q4(x: String?) {
    if (x != null) x.also2 { it!! }
}

fun q5(x: String?) {
    if (x != null) listOf(x).forEach { it!! }
}

fun q6(x: String?) {
    if (x != null) same(x) { it!! }
}

fun q7(x: String?) {
    x.also2 { it!! }
}

fun q8(x: String?) {
    if (x != null) with(x) { this!! }
}

fun q9(x: String?) {
    if (x != null) x.run { this!! }
}

fun q10(x: String?, l: List<String?>) {
    l.each { it!! }
    for (e in l) { e!! }
    for (e in listOf("a")) { e!! }
    l.forEach { y -> y!! }
    l.map { it?.length }
    l.filterNotNull().forEach { it!! }
}

fun q11(x: String?) {
    x?.let { a -> a.let { b -> b!! } }
}

fun q12(x: String?) {
    x?.length?.let { it!! }
    x?.length.let { it!! }
}

class O(val v: String?, val o: O?)

fun i1(o: O?) {
    val n = o?.v
    if (n != null) o!!
}

fun i2(o: O?) {
    val n = o?.v
    if (n != null) o.v!!
}

fun i3(o: O) {
    val n = o.v
    if (n != null) o.v!!
}

fun i4(o: O) {
    val n = o.v
    if (o.v != null) n!!
}

fun i5(o: O?) {
    val n = o?.o?.v
    if (n != null) {
        o!!
    }
}

fun i6(o: O?) {
    val n = o?.o?.v
    if (n != null) {
        o.o!!
    }
}

class F1 { open val v: String? = null }
open class F2 { val v: String? = null; open val w: String? = null }
class F3 : F2() { override val w: String? = null }
open class F4 : F2() { final override val w: String? = null }
abstract class F5 { abstract val v: String? }
enum class F6 { A; val v: String? = null }
interface F7 { val v: String? }
data class F8(val v: String?, override val w: String?) : F2x()
open class F2x { open val w: String? = null }

fun s1(f: F1) { if (f.v != null) f.v!! }
fun s2(f: F2) { if (f.v != null) f.v!! }
fun s3(f: F2) { if (f.w != null) f.w!! }
fun s4(f: F3) { if (f.w != null) f.w!! }
fun s5(f: F4) { if (f.w != null) f.w!! }
fun s6(f: F5) { if (f.v != null) f.v!! }
fun s7(f: F6) { if (f.v != null) f.v!! }
fun s8(f: F7) { if (f.v != null) f.v!! }
fun s9(f: F8) { if (f.v != null) f.v!! }
fun s10(f: F8) { if (f.w != null) f.w!! }
fun s11(f: F2) { if (f is F3 && f.w != null) f.w!! }

class K1(val p: String, q: String?) {
    val a = p ?: "x"
    val b = p?.length
    val c = q!!
    val d = q!!
    val e = p!!
    init {
        p!!
        q!!
    }
    constructor(z: Int) : this("a", "b") {
        p!!
    }
}

val top1 = "a"
val top2 = top1 ?: "b"
val top3 = top1?.length
val top4: String? = null
val top5 = top4!!

fun w1(x: String?): Int {
    return when {
        x == null -> 1
        x.isEmpty() -> x!!.length
        else -> 2
    }
}

fun w2(x: Any?): Int {
    return when (x) {
        is String, is Int -> { x!!; 1 }
        else -> 2
    }
}

fun w3(x: String?, y: String?) {
    when {
        x == null || y == null -> return
    }
    x!!
}

fun w4(x: String?) {
    val r = x?.length ?: return
    val q = x?.length
    q!!
    use(r)
}

fun w5(x: String?) {
    val y = x ?: ""
    y!!
    val z = x.orEmpty()
    z!!
    val w = x?.trim()
    w!!
    val u = x?.trim() ?: ""
    u!!
}

fun w6(a: String?, b: String?) {
    if (a != null && b != null) {
        a!!
        b!!
    } else {
        a!!
    }
}

fun w7(a: String?, b: String?) {
    if (a == null || b == null) {
        a!!
    } else {
        a!!
        b!!
    }
}

fun w8(a: String?) {
    val b = a
    if (a != null) b!!
    var c = a
    if (a != null) c!!
    c = foo()
    if (a != null) c!!
}

fun w9(l: List<String>?, m: Map<String, String?>) {
    l?.size
    if (l != null) l?.size
    m["a"]!!
    m.get("a")!!
    l!![0]!!
    l.first()!!
    l.firstOrNull()!!
}

fun w10(x: String?) {
    lateinit var s: String
    s = "a"
    s!!
    s?.length
    val n: Int? = x?.length
    n?.plus(1)
    n ?: 0
}
