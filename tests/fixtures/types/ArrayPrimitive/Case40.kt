package c40

// Functions of the project named arrayOf and emptyArray.
fun arrayOf(x: Int): IntArray = intArrayOf(x)

fun emptyArray(): Array<Long> = kotlin.emptyArray()

fun useTop() = arrayOf(1)

fun useEmpty() = emptyArray()

fun local() {
    fun arrayOf(): Array<String> = kotlin.arrayOf("a")
    arrayOf()
}

fun localPrimitive() {
    fun arrayOf(vararg x: Char): Array<Char> = x.toTypedArray()
    arrayOf('a')
}
