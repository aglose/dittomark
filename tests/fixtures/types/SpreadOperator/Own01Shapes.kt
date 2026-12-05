package own01

fun v(vararg xs: Int) {}
fun s(vararg xs: String) {}
fun <T> g(vararg xs: T) {}
fun <T> pair(a: String, vararg xs: T, b: String = "") {}

class Ctor(vararg val items: Int) {
    val copy = v(*items)
    init {
        v(*items)
    }

    fun m() {
        v(*items)
    }
}

class Ctor2(vararg items: Int) {
    val copy = v(*items)
    init {
        v(*items)
    }

    fun m(): Int = 1
}

open class Parent(vararg xs: Int)
class Child(vararg ys: Int) : Parent(*ys)
class Child2(arr: IntArray) : Parent(*arr)
class Child3 : Parent {
    constructor(vararg zs: Int) : super(*zs)
    constructor(a: IntArray, b: Int) : this(*a)
}

enum class En(vararg xs: Int) {
    A(*intArrayOf(1)),
    B(*IntArray(2)),
}

annotation class Ann(vararg val names: String)

@Ann(*arrayOf("a"))
class Annotated

@Suppress(*arrayOf("a"))
class Annotated2

fun locals(arr: IntArray, boxed: Array<String>, list: List<String>, vararg rest: Int) {
    v(*arr)
    v(*rest)
    v(*intArrayOf(1, 2))
    v(*IntArray(3))
    v(*IntArray(3) { it })
    v(*arr.copyOf())
    v(*arr, 1)
    v(1, *arr, *rest)
    v(*arr, *arr)
    v(*(intArrayOf(1)))
    v(*if (arr.isEmpty()) arr else rest)
    v(*run { arr })
    v(*list.map { it.length }.toIntArray())
    s(*boxed)
    s(*list.toTypedArray())
    s(*arrayOf("x"))
    s(*arrayOf<String>())
    s(*emptyArray<String>())
    s(*arrayOfNulls<String>(2))
    s(*Array(2) { "" })
    s(*kotlin.arrayOf("a"))
    s(*boxed.copyOf())
    s(*boxed.sortedArray())
    g(*arrayOf(1))
    g(*boxed)
    g(*rest.toTypedArray())
    pair("a", *boxed, b = "c")
    pair("a", *arrayOf("x"))
    pair<String>("a", *boxed)
    v(xs = *arr)
    v(xs = *rest)
    listOf(*boxed)
    arrayOf(*boxed)
    intArrayOf(*arr)
    intArrayOf(*rest)
    mutableListOf(*boxed)
    setOf(*boxed).also { s(*it.toTypedArray()) }
    v(*uintArrayToInts())
    v(*boxedInts(boxed))
}

fun uintArrayToInts(): IntArray = intArrayOf()
fun boxedInts(a: Array<String>): IntArray = intArrayOf()

fun lambdaArg(arr: IntArray, f: (IntArray) -> Unit) {
    v(*arr)
    f(arr)
    run { v(*arr) }
    listOf(1).forEach { v(*arr) }
}

fun shadow(vararg bla: Int) {
    run {
        val bla = intArrayOf(1)
        v(*bla)
    }
    val h = { bla: IntArray -> v(*bla) }
    fun inner(bla: IntArray) = v(*bla)
}

fun varargInLambda(vararg bla: Int) {
    val h = { v(*bla) }
    fun inner() = v(*bla)
    object : Thread() {
        override fun run() = v(*bla)
    }
}

fun nullables(arr: IntArray?, vararg xs: Int) {
    v(*arr!!)
    v(*arr ?: xs)
    v(*arr ?: intArrayOf())
    v(*(arr ?: xs))
}

object Holder {
    val shared = intArrayOf(1)
    fun f() = v(*shared)
}

fun qualified() {
    v(*Holder.shared)
    v(*Holder.shared.copyOf())
    v(*kotlin.intArrayOf(1))
    v(*java.util.Collections.emptyList<Int>().toIntArray())
}

fun callsOnly(a: IntArray) = String.format("%d", *a.toTypedArray())

fun javaVararg(a: Array<String>) {
    java.util.Arrays.asList(*a)
    java.nio.file.Paths.get("a", *a)
    String.format("%s", *a)
    "x".format(*a)
}

fun ctorCalls(a: Array<String>) {
    ProcessBuilder(*a)
    java.io.File(".").resolve("x").let { _ -> }
    Throwable().also { _ -> }
    listOf(*Array(1) { "a" })
    listOf(*arrayOf(*a))
    arrayOf(*a, *a)
}
