package own.shadow

fun <T> Array<T>.isEmpty(): Boolean = false
fun List<Int>.count(): Int = 5
fun String.isEmpty(a: Int): Boolean = true

fun r1(x: Array<String>?) = x == null || x.isEmpty()
fun r2(x: Array<String>?) = x == null || x.count() == 0
fun r3(x: List<Int>?) = x == null || x.count() == 0
fun r4(x: Set<Int>?) = x == null || x.count() == 0
fun r5(x: String?) = x == null || x.isEmpty()
fun r6(x: List<Int>?) = x == null || x.isEmpty()

class Local {
    fun List<Int>.isEmpty(): Boolean = false
    fun r7(x: List<Int>?) = x == null || x.isEmpty()
    fun r8(x: Set<Int>?) = x == null || x.isEmpty()
}

fun r9(x: List<Int>?): Boolean {
    fun List<Int>.isEmpty(): Boolean = false
    return x == null || x.isEmpty()
}

fun r10(x: Set<Int>?): Boolean {
    val isEmpty = { s: Set<Int> -> true }
    return x == null || x.isEmpty()
}

fun r11(x: Set<Int>?, count: Int): Boolean {
    return x == null || x.count() == 0
}
