@file:JvmName("RowsE3")
@file:Suppress("unused")

package sample.rows

import java.util.concurrent.TimeUnit
import kotlin.collections.List as KList
import kotlin.text.Regex

annotation class Marker(val value: String = "", val level: Int = 0)

interface Shape {
    val sides: Int
    fun area(): Double
}

sealed class Node(val label: String) {
    data class Leaf(val value: Int, var tag: String = "leaf") : Node("leaf")
    data object Empty : Node("empty")
    object Root : Node("root") {
        const val DEPTH = 0
        lateinit var current: Node
    }
}

open class Base(val id: Int) {
    open fun describe(): String = "base $id"
}

@Marker("main", level = 2)
class Sample(
    private val name: String,
    var count: Int = 0,
    @get:JvmName("flag") val enabled: Boolean = true,
    vararg tags: String,
) : Base(count), Shape {
    val sides: Int = 4
    private var cache: Map<String, List<Int>> = emptyMap()
    lateinit var late: String
    val lazyValue by lazy { name.length }

    init {
        println("init $name")
    }

    constructor(name: String) : this(name, 1)

    constructor(id: Int, name: String) : this(name, id, false, "a", "b") {
        println("secondary")
    }

    override fun area(): Double = 1.0 * sides

    fun use(): String {
        val a = (count)
        val b = ((count + 1))
        val c = (@Suppress("x") count)
        val d = loop@ for (i in 0..3) {
            if (i == 2) break@loop
        }
        var local = 1
        fun inner(x: Int, y: String = "") = x + y.length
        class Local(val p: Int)
        val obj = object : Shape {
            override val sides: Int = 3
            override fun area(): Double = 0.5
        }
        val (first, second) = Pair(1, "two")
        val lam = { (x, y): Pair<Int, Int>, z: Int -> x + y + z }
        val neg = -local
        val nn = late!!.length
        val text = """
            multi
            line $name
        """.trimIndent()
        val emoji = "a😀b 😀 ${count}"
        val kind = when (count) {
            0 -> "zero"
            in 1..5 -> "few"
            else -> "many"
        }
        val pick = if (count > 0) "pos" else "neg"
        val ref = ::inner
        val lenRef = String::length
        val named = call(a = 1, b = "x", c = { it })
        val tick = call(1, "y") { it + 1 }
        val back = call(`weird name` = 1, b = "z")
        return "$a$b$c$d$kind$pick$neg$nn$text$emoji$ref$lenRef$named$tick$back$obj$first$second$lam"
    }

    private fun call(a: Int = 0, b: String = "", c: (Int) -> Int = { it }, `weird name`: Int = 0): Int = c(a) + b.length + `weird name`

    inner class Inner(val q: Int) {
        fun outer(): Sample = this@Sample
    }

    class Nested {
        val items: List<String> = listOf()
        var changed: Boolean = false
            get() = field
    }

    enum class Color(val rgb: Int) {
        RED(0xFF0000),
        GREEN(0x00FF00) {
            override fun label(): String = "green"
        },
        ;

        open fun label(): String = name
    }

    companion object Named {
        const val KEY = "key"
        val shared = Regex("a+")
        fun make(): Sample = Sample("made")
    }

    companion object {
        val other = 1
    }
}

class Plain {
    companion object {
        fun helper() = 1
    }
}

class Tail(a: Int, b: Int) : Base(a) {
    constructor(a: Int) : this(a, 0)
    constructor() : this(0)
}

val top: Int = 5
var topVar = "x"
const val TOP_CONST = 1

fun String.shout(): String = uppercase() + "!"

fun KList<Int>.total(): Int = fold(0) { acc, v -> acc - -v }

fun callIt(f: (Int, String) -> Unit, g: Int.() -> String, vararg rest: Any?) {
    f(1, "a")
    1.g()
    TimeUnit.SECONDS.toString()
    rest.forEach { it?.hashCode() }
}

fun typeArgs() {
    val m: Map<String, List<Pair<Int, Set<String>>>> = mapOf()
    val l = listOf<Int>(1, 2, 3)
    val q = m.entries.firstOrNull { (key, value) -> key.isEmpty() && value.isEmpty() }
    println(q?.key ?: l)
}

fun annotated(@Suppress("UNUSED_PARAMETER") x: Int, y: Int) = x - y

fun picker(): (Int) -> Int = { it }

fun calleeForms(f: (Int) -> Int, s: String) {
    picker()(1)
    (f)(2)
    s.length.toString().trim().let { it.length }
    val r = s::length
    val t = String::trim
    s?.toInt()
    (s).length
}

abstract class AbstractBase {
    abstract fun f(): Int

    fun loops(xs: List<Pair<Int, Int>>) {
        for (x in 1..3) println(x)
        for ((a, b) in xs) println(a + b)
    }
}
