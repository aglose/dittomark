package own03

fun v(vararg xs: Int) {}

fun arrayOf(vararg x: Int): IntArray = x
fun emptyArray(): IntArray = IntArray(0)

class IntArrayLike(vararg x: Int)

fun f() {
    v(*arrayOf(1))
    v(*emptyArray())
    v(*kotlin.intArrayOf(1))
    v(*intArrayOf(1))
}

class Holder {
    fun intArrayOf(vararg x: Int): IntArray = x
    fun g() {
        v(*intArrayOf(1))
        v(*kotlin.intArrayOf(1))
    }
}

fun h(a: IntArray) {
    fun intArrayOf(vararg x: Int): IntArray = x
    v(*intArrayOf(1))
    v(*a)
}

@Suppress("SpreadOperator")
fun suppressed(a: IntArray) {
    v(*a)
}

@Suppress("SpreadOperator")
class SuppressedClass {
    fun m(a: IntArray) = v(*a)
}
