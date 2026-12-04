package app.pkg

fun folding(n: Int) {
    val a1 = IntArray(n) { 1_000 - 1_000 }
    val a2 = LongArray(n) { 0_0L }
    val a3 = DoubleArray(n) { 0_0.0 }
    val a4 = IntArray(n) { 0x0_0 }
    val a5 = IntArray(n) { (0_0) }
    val a6 = IntArray(n) { -0_0 }
    val a7 = LongArray(n) { 0x0L }
    val a8 = FloatArray(n) { 0F }
    val a9 = DoubleArray(n) { 0.0e0 }
    val b1 = IntArray(n) { 1 / 2 }
    val b2 = DoubleArray(n) { 1.0 - 1.0 }
    val b3 = IntArray(n) { 0 shl 1 }
    val b4 = IntArray(n) { 0 and 1 }
    val b5 = ByteArray(n) { 0.toByte() }
    val b8 = IntArray(n) { 5 % 5 }
    val b9 = IntArray(n) { 2 * 0 }
    val c1 = IntArray(n) { 0.inc() - 1 }
    val c2 = IntArray(n) { 0.unaryMinus() }
    val c3 = IntArray(n) { 0.plus(0) }
    val c4 = IntArray(n) { 0x00 }
    val c5 = IntArray(n) { 00 }
    val c6 = LongArray(n) { 0L + 0 }
    val c7 = IntArray(n) { 0.0.toInt() }
    val c8 = IntArray(n) { 0.5.toInt() }
    val c9 = IntArray(n) { 1 shr 1 }
    val d1 = IntArray(n) { -(0) }
    val d2 = IntArray(n) { 0 - 0 }
    val d3 = IntArray(n) { 0 + 0 }
    val d4 = IntArray(n) { 1_0 - 10 }
    val d5 = DoubleArray(n) { 1.0 / 0 }
    val d7 = IntArray(n) { 0 as Int? ?: 1 }
    val d8 = IntArray(n) { (0 as Number).toInt() }
    val d9 = IntArray(n) { 0.toShort().toInt() }
    val e1 = DoubleArray(n) { 0.0 * -1 }
    val e2 = IntArray(n) { 0 xor 0 }
    val e3 = IntArray(n) { 0.coerceAtLeast(0) }
    val e4 = IntArray(n) { 1 ushr 1 }
    val e5 = IntArray(n) { 0.inv().inv() }
    val e6 = IntArray(n) { 0B0 }
    val e7 = IntArray(n) { 0X0 }
    val e8 = LongArray(n) { 0l }
    val e9 = IntArray(n) { 1.compareTo(1) }
}
