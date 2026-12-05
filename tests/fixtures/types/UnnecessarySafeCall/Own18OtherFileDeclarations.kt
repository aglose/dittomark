package p16

fun mk(): String? = null
fun mk2(): String = ""
fun mk2(a: Int): String? = null
fun <T> gen(t: T): T = t

class Foo(val name: String?)
fun Foo(a: Int): Foo? = null

interface Bar
fun Bar(): Bar? = null

val tx = mk()
val ty = mk2()
val ty1 = mk2(1)
val tz = Foo(1)
val tz0 = Foo("a")
val tb = Bar()
val tg = gen("a")
val tgn = gen(mk())
val tl = listOf(mk())
val ts = "a"
val tn = null
val ti = 1
val tc = mk() ?: "a"
val tq = if (ti > 0) "a" else null

fun inf() = mk()
fun inf2() = mk2()
fun inf3() = Foo(1)
fun inf4() = "a"
fun inf5() = gen(mk())

class Holder(val declared: String?, val sure: String) {
    val a = mk()
    val b = mk2()
    val c = Foo("a")
    val d = Foo(1)
    val e = sure
    val f = declared
    val g = sure.length
    val h = declared?.length
    var v: String? = null
    val w: String? get() = null
    val lazyOne by lazy { mk() }

    fun m() = mk()
    fun m2() = sure

    companion object {
        val ca = mk()
        val cb = "x"
        const val CC = "c"
    }
}

object Single {
    val a = mk()
    val b = "b"
    val c: String? = null
}

enum class E(val label: String?) { A("a"), B(null) }

data class D(val x: String?, val y: Int)
