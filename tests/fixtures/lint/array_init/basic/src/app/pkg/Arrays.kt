package app.pkg

const val ZERO = 0

fun arrays(n: Int) {
    val a1 = IntArray(n) { 0 }
    val a2 = LongArray(n) { 0L }
    val a3 = DoubleArray(n) { 0.0 }
    val a4 = FloatArray(n) { 0f }
    val a5 = ByteArray(n) { 0 }
    val a6 = ShortArray(n) { 0 }
    val a7 = BooleanArray(n) { false }
    val a8 = CharArray(n) { 0.toChar() }
    val a9 = IntArray(n) { 1 }
    val b1 = IntArray(n, { 0 })
    val b2 = IntArray(size = n, init = { 0 })
    val b3 = IntArray(init = { 0 }, size = n)
    val b4 = IntArray(n) { -0 }
    val b5 = IntArray(n) { (0) }
    val b6 = IntArray(n) { 1 - 1 }
    val b8 = IntArray(n) { 0x0 }
    val b9 = DoubleArray(n) { 1e-400 }
    val c1 = IntArray(n) { i -> 0 }
    val c2 = IntArray(n) { return@IntArray 0 }
    val c3 = IntArray(n) l@{ 0 }
    val c4 = IntArray(n, fun(_: Int): Int { return 0 })
    val c5 = IntArray(n, fun(_: Int) = 0)
    val c6 = kotlin.IntArray(n) { 0 }
    val c8 = Array(n) { 0 }
    val c9 = IntArray(n) { println(); 0 }
    val d2 = IntArray(n) { 0.toInt() }
    val d3 = IntArray(n) { +0 }
    val d4 = LongArray(n) { 0.toLong() }
    val d5 = IntArray(n) { it * 0 }
    val d6 = IntArray(n) { /* c */ 0 }
    val d7 = IntArray(n) { 0; }
    val d8 = UIntArray(n) { 0u }
    val d9 = DoubleArray(n) { -0.0 }
    val e2 = IntArray(n) { 0b0 }
    val e3 = FloatArray(n) { .0f }
    val e4 = DoubleArray(n) { 0e10 }
    val e5 = IntArray(n) { if (true) 0 else 0 }
    val e6 = DoubleArray(n) { 0.0 + 0 }
    val e8 = IntArray(n) { @Suppress("x") 0 }
    val e9 = IntArray(n, ({ 0 }))
    val f1 = IntArray(n) { 0x7fffffff + 1 }
    val f2 = LongArray(n) { 0x7fffffffffffffff + 1 + 0x7fffffffffffffff + 1 }
    val f3 = IntArray(n) { 1 / 0 }
    val f4 = DoubleArray(n) { 0.0 / 0.0 }
    val f5 = IntArray(n) { 65536.toShort().toInt() }
    val f6 = IntArray(n) { 256.toByte().toInt() }
    val f7 = FloatArray(n) { 1e-50f }
    val f8 = DoubleArray(n) { 1e-50f.toDouble() }
    val f9 = IntArray(n) { 1.5.toInt() - 1 }
    val g1 = IntArray(n) { 0x8000_0000.toInt() + 0x7fffffff + 1 }
    val g2 = IntArray(n) { -1 ushr 31 shr 1 }
    val g3 = LongArray(n) { 1L shl 64 xor 1L }
    val g4 = IntArray(n) { 7 % -1 }
    val g5 = IntArray(n) { 2.compareTo(1) - 1 }
    val g6 = DoubleArray(n) { 0.5 % 0.25 }
    val g7 = IntArray(n) { 0.minus(1).plus(1) }
}
