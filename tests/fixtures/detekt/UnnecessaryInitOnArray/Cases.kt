package cases

val d01 = IntArray(10) { 0 }
val d02 = IntArray(10) { 0.toInt() }
val d03 = UIntArray(10) { 0u }
val d04 = UIntArray(10) { 0.toUInt() }
val d05 = FloatArray(10) { 0F }
val d06 = FloatArray(10) { 0.0F }
val d07 = FloatArray(10) { 0f }
val d08 = FloatArray(10) { 0.0f }
val d09 = FloatArray(10) { 0.toFloat() }
val d10 = LongArray(10) { 0L }
val d11 = LongArray(10) { 0.toLong() }
val d12 = ULongArray(10) { 0uL }
val d13 = ULongArray(10) { 0.toULong() }
val d14 = BooleanArray(10) { false }
val d15 = ByteArray(10) { 0.toByte() }
val d16 = ByteArray(10) { 0 }
val d17 = UByteArray(10) { 0.toUByte() }
val d18 = UByteArray(10) { 0u }
val d19 = CharArray(10) { '\u0000' }
val d20 = CharArray(10) { 0.toChar() }
val d21 = LongArray(10) { 0l }
val d22 = ShortArray(10) { 0.toShort() }
val d23 = ShortArray(10) { 0 }
val d24 = UShortArray(10) { 0.toUShort() }
val d25 = UShortArray(10) { 0 }
val d26 = DoubleArray(10) { 0.0 }
val d27 = DoubleArray(10) { 0.toDouble() }

val w01 = IntArray(10)
val w02 = UIntArray(10)
val w03 = FloatArray(10)
val w04 = LongArray(10)
val w05 = ULongArray(10)
val w06 = BooleanArray(10)
val w07 = ByteArray(10)
val w08 = UByteArray(10)
val w09 = CharArray(10)

val n01 = IntArray(10) { 1 }
val n02 = UIntArray(10) { 1u }
val n03 = LongArray(10) { 1L }
val n04 = ULongArray(10) { 1uL }
val n05 = BooleanArray(10) { true }
val n06 = ByteArray(10) { 1.toByte() }
val n07 = UByteArray(10) { 1.toUByte() }
val n08 = DoubleArray(10) { 1.0 }
val n09 = CharArray(10) { 'A' }

// A default value of another type's list, or written another way.
val o01 = IntArray(10) { 0L }
val o02 = IntArray(10) { 0u }
val o03 = IntArray(10) { 00 }
val o04 = IntArray(10) { 0x0 }
val o05 = IntArray(10) { -0 }
val o06 = IntArray(10) { (0) }
val o07 = IntArray(10) { 0 .toInt() }
val o08 = IntArray(10) { 0.toInt( ) }
val o09 = UIntArray(10) { 0U }
val o10 = UIntArray(10) { 0 }
val o11 = FloatArray(10) { 0.0 }
val o12 = FloatArray(10) { 0 }
val o13 = FloatArray(10) { .0f }
val o14 = LongArray(10) { 0 }
val o15 = ULongArray(10) { 0UL }
val o16 = ULongArray(10) { 0ul }
val o17 = ULongArray(10) { 0u }
val o18 = BooleanArray(10) { !true }
val o19 = ByteArray(10) { 0u }
val o20 = UByteArray(10) { 0 }
val o21 = DoubleArray(10) { 0.0f }
val o22 = DoubleArray(10) { 0 }
val o23 = DoubleArray(10) { 0.00 }
val o24 = CharArray(10) { '\u0001' }
val o25 = CharArray(10) { '\0' }
val o26 = CharArray(10) { 0 }
val o27 = CharArray(10) { Char(0) }
val o28 = Array(10) { 0 }
val o29 = Array<Int>(10) { 0 }
val o30 = IntArray(10) { return@IntArray 0 }

val s1 = IntArray(10) {
    println("side effect")
    0
}
val s2 = IntArray(10) {
    val x = 5
    println(x)
    0
}
val s3 = IntArray(10) {
    println(""); 0
}

val e1 = ArrayList<Int>(10)
val e2 = IntArray(10) { it }
val e3 = IntArray(10) { it * 2 }
val defaultValue = 0
val e4 = IntArray(10) { defaultValue }

fun createArray(): IntArray {
    return IntArray(10) { 0 }
}

class Test {
    val array = IntArray(10) { 0 }
}

fun shapes(n: Int) {
    val a = IntArray(n) { _ -> 0 }
    val b = IntArray(n) { i -> 0 }
    val c = IntArray(n) { it -> 0 }
    val d = IntArray(n, { 0 })
    val e = IntArray(size = n, init = { 0 })
    val f = IntArray(init = { 0 }, size = n)
    val g = IntArray(n) {
        0
    }
    val h = IntArray(n) { /* zero */ 0 }
    val i = IntArray(n) { 0 /* zero */ }
    val j = IntArray(n) {
        // zero
        0
    }
    val k = IntArray(n) { }
    val l = IntArray(n) { /* 0 */ }
    val m = IntArray(n) { 0; }
    val o = IntArray(n) { ; 0 }
    val p = IntArray(n) label@{ 0 }
    val q = IntArray(n, label@{ 0 })
    val r = IntArray(n, ({ 0 }))
    val s = kotlin.IntArray(n) { 0 }
    val t = `IntArray`(n) { 0 }
    val u = IntArray(n, fun(i: Int): Int = 0)
    val v = IntArray(n, ::zero)
    val w = IntArray(IntArray(3) { 0 }.size) { 0 }
    val x = IntArray(n) { IntArray(3) { 0 }.size }
    val y = listOf(IntArray(n) { 0 }, IntArray(n) { 1 })
    val z = IntArray({ 1 }(), { 0 })
    val aa = IntArray({ 0 }, { 1 })
    val ab = IntArray(n) { 0 }.also { it.fill(1) }
    val ac = BooleanArray(n) { false }.size
    val ad = IntArray<Int>(n) { 0 }
    val ae = IntArray { 0 }
    val af = IntArray(n) { 1 } { 0 }
    val ag = IntArray(n) { 0 } { 1 }
    val ah = intArray(n) { 0 }
    val ai = x.IntArray(n) { 0 }
}

fun zero(i: Int): Int = 0
