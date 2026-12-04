package app.pkg.other

class ShortArray(n: Int, init: (Int) -> Int)
class ByteArray(n: Int, init: (Int) -> Int)
class MyArray(n: Int, init: (Int) -> Int)

fun shadow(n: Int) {
    val a = ByteArray(n) { 0 }
    val b = MyArray(n) { 0 }
    val c = FloatArray(n) { 0f }
}

class Outer {
    class FloatArray(n: Int, init: (Int) -> Float)

    fun inner(n: Int) {
        val c = FloatArray(n) { 0f }
        val d = DoubleArray(n) { 0.0 }
    }
}
