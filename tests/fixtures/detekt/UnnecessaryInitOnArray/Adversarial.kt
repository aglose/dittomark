package cases

fun adv(n: Int) {
    val a = IntArray(n) { /* c */ 0 }
    val b = IntArray(n) {
        // comment
        0
    }
    val c = IntArray(n) { 0; }
    val d = IntArray(n) { ; 0 }
    val e = IntArray(n) { i -> 0 }
    val f = IntArray(n) { -> 0 }
    val g = IntArray(n) { (0) }
    val h = IntArray(n) { 0 /* trailing */ }
    val i = kotlin.IntArray(n) { 0 }
    val j = `IntArray`(n) { 0 }
    val k = IntArray(n, { 0 })
    val l = IntArray(n, init = { 0 })
    val m = IntArray(init = { 0 }, size = n)
    val o = IntArray(n) { 0 }.size
    val p = IntArray(n) { return@IntArray 0 }
    val q = IntArray(n) { 0x0 }
    val r = LongArray(n) { 0L }
    val s = DoubleArray(n) { 0.0 }
    val t = CharArray(n) { '\u0000' }
    val u = BooleanArray(n) { false }
    val v = IntArray(n) { 0 } + IntArray(n) { 1 }
    val w = arrayOf(IntArray(n) { 0 })
    val x = IntArray(n) { IntArray(n) { 0 }.size }
    val y = IntArray(n) {}
    val z = IntArray(n) { _ -> 0 }
    val aa = IntArray(n) { 0 }; val bb = ByteArray(n) { 0 }
    val cc = IntArray<Int>(n) { 0 }
    val dd = IntArray(n) {
        0
    }
    val ee = IntArray(n) { if (true) 0 else 0 }
    val ff = Array(n) { 0 }
    val gg = intArrayOf(0)
    val hh = IntArray(n) { 0 } as IntArray
}

class InClass(val n: Int) {
    val p = IntArray(n) { 0 }
    init { IntArray(n) { 0 } }
    fun f(a: IntArray = IntArray(n) { 0 }) = "${IntArray(n) { 0 }}"
    companion object {
        val o = object { val q = FloatArray(1) { 0f } }
    }
}

fun suppressed(n: Int) {
    @Suppress("UnnecessaryInitOnArray")
    val a = IntArray(n) { 0 }
    val b = @Suppress("UnnecessaryInitOnArray") IntArray(n) { 0 }
    val c = IntArray(n) @Suppress("UnnecessaryInitOnArray") { 0 }
    val é = "😀"; val d = IntArray(n) { 0 }
}
