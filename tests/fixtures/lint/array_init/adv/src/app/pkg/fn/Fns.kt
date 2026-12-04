package app.pkg.fn

fun ByteArray(n: Int, init: (Int) -> Byte): kotlin.ByteArray = kotlin.ByteArray(n, init)

fun topLevelFunction(n: Int) {
    val a = ByteArray(n) { 0 }
}

class Members {
    fun IntArray(n: Int, init: (Int) -> Int): kotlin.IntArray = kotlin.IntArray(n, init)
    fun member(n: Int) {
        val a = IntArray(n) { 0 }
        val b = LongArray(n) { 0 }
    }

    companion object {
        class CharArray(n: Int, init: (Int) -> Char)
    }
    fun companionNested(n: Int) {
        val a = CharArray(n) { 0.toChar() }
        val b = FloatArray(n) { 0f }
    }
}

fun localFunction(n: Int) {
    fun FloatArray(n: Int, init: (Int) -> Float): kotlin.FloatArray = kotlin.FloatArray(n, init)
    val a = FloatArray(n) { 0f }
}

fun localClass(n: Int) {
    val before = DoubleArray(n) { 0.0 }
    class DoubleArray(n: Int, init: (Int) -> Double)
    val a = DoubleArray(n) { 0.0 }
}

fun folding(n: Int) {
    val a = DoubleArray(n) { 0.0.compareTo(-0.0) - 1.0 }
    val b = IntArray(n) { 0.0.compareTo(-0.0) }
    val c = IntArray(n) { (-0.0).compareTo(0.0) + 1 }
    val e = IntArray(n) { 0f.compareTo(-0f) }
    val f = IntArray(n) { 0.0.equals(0.0).hashCode() }
    val g = IntArray(n) { 0U.toInt() }
    val h = LongArray(n) { 0.toChar().code.toLong() }
    val i = IntArray(n) { 0.rem(1) }
    val j = IntArray(n) { 0.mod(1) }
    val k = IntArray(n) { 0.floorDiv(1) }
    val l = DoubleArray(n) { 0.0.rem(1.0) }
    val m = IntArray(n) { (0).plus(0) }
    val o = IntArray(n) { 0 .plus(0) }
    val p = IntArray(n) { 0?.plus(0) ?: 0 }
    val q = IntArray(n) { 0x0L.toInt() }
    val r = FloatArray(n) { 0.0.toFloat() }
    val s = IntArray(n) { 0.0f.toInt() }
    val t = IntArray(n) { -2147483648 + -2147483648 }
    val u = IntArray(n) { 0.toShort() + 0.toByte() }
    val v = IntArray(n) { 1.0.toInt() - 1L.toInt() }
    val w = IntArray(n) { 0.minus(0) }
    val x = LongArray(n) { 0L }
    val y = IntArray(n) { 0.times(1).div(1) }
    val z = IntArray(n) { 0x0.inv().inv() }
}

fun more(n: Int) {
    val a = IntArray(n) { 1.toUInt().toInt() - 1 }
    val b = IntArray(n) { 0b1.shl(31).ushr(31) - 1 }
    val c = IntArray(n) { 0.and(1) }
    val e = IntArray(n) { 1e10.toInt() - 2147483647 }
    val f = FloatArray(n) { 1f - 1 }
    val g = DoubleArray(n) { 0.1 + 0.2 - 0.3 }
    val h = DoubleArray(n) { 0.5 - 0.25 - 0.25 }
    val i = IntArray(n) { 'a' - 'a' }
    val j = IntArray(n) { 1_0 - 10 }
    val k = IntArray(n) { 00 }
    val l = DoubleArray(n) { 1.0e-324 }
    val m = FloatArray(n) { 1e-46f }
    val o = DoubleArray(n) { 0.0.unaryMinus() }
    val p = IntArray(n) { 0.unaryPlus() }
    val q = IntArray(n) { (0 as Int) }
    val r = IntArray(n) { 0 /* comment */ }
    val s = IntArray(n) {
        0
    }
}

fun signs(n: Int) {
    val a = LongArray(n) { -2147483649 + 2147483649 }
    val b = IntArray(n) { -0x80000000 + -0x80000000 }
    val c = IntArray(n) { -2147483648L.toInt() + -2147483648 }
    val d = IntArray(n) { '\u0000'.code }
    val e = IntArray(n) { '\n' - '\n' }
    val f = IntArray(n) { ('a' + 1) - 'b' }
    val g = IntArray(n) { 'b'.compareTo('b') }
    val h = LongArray(n) { (0 as Long) }
    val i = IntArray(n) { 0.mod(-3) }
    val j = IntArray(n) { (-3).mod(3) }
    val k = IntArray(n) { (-1).floorDiv(2) + 1 }
    val l = LongArray(n) { 5L.mod(5) }
    val m = DoubleArray(n) { (-1.0).mod(1.0) }
    val o = IntArray(n) { 'é' - 'é' }
    val p = IntArray(n) { ('a' - 1).code - 96 }
    val q = IntArray(n) { (0 as? Int) ?: 0 }
    val r = CharArray(n) { 'a' - 'a' }
}

annotation class A

fun annotated(n: Int) {
    val a = IntArray(n) @A { 0 }
    val b = IntArray(n, @A { 0 })
    val c = IntArray(n, @A fun(_: Int) = 0)
    val d = IntArray(n) @A lbl@{ 0 }
    val e = `IntArray`(n) { 0 }
}
