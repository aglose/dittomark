package test.pkg

import androidx.annotation.CheckResult
import org.jetbrains.annotations.Contract
import java.net.URI
import java.net.URL

object MyObject

class Box(val value: Int) {
    @JvmField
    val field: Int = 1

    val customGetter: Int
        get() = value + 1

    val lazyProp: Int by lazy { 42 }

    operator fun plus(other: Box): Box = Box(value + other.value)

    @Contract(pure = true)
    fun pureCalc(): Int = value * 2

    @Contract(pure = false)
    fun impureCalc(): Int = value * 2

    @CheckResult
    fun checkedCalc(): Int = value * 2

    fun testThis() {
        this.toString()
        toString()
        value
        customGetter
        lazyProp
    }

    init {
        1 + 2
        "init literal"
    }
}

fun sideEffect(): Int = 1

fun testNoOp(
    s: String,
    js: java.lang.String,
    n: Int,
    b: Boolean,
    box: Box,
    uri: URI,
    url: URL,
    buf: CharArray,
) {
    // Unused literals
    42
    "hello"
    true
    'a'
    null
    3.14

    // Used literals
    val used = 42
    println(used)

    // Unused simple name references
    s
    n
    Unit
    MyObject

    // Unused pure method calls & properties
    s.trim()
    s.substring(1)
    s.length
    s.toString()
    s.hashCode()
    s.equals("a")
    js.getBytes("UTF-8")
    js.getChars(0, 1, buf, 0)

    n.toString()
    n.hashCode()
    Integer.valueOf(1)
    Integer.parseInt("123")
    try {
        Integer.parseInt("bad")
    } catch (_: NumberFormatException) {
    }

    uri.host
    uri.toASCIIString()
    url.host
    url.openConnection()
    url.getContent()

    box.toString()
    box.hashCode()
    box.equals(box)
    box.javaClass
    box.pureCalc()
    box.impureCalc()
    box.checkedCalc()
    box.value
    box.field
    box.customGetter
    box.lazyProp

    // Binary expressions
    1 + 2
    n == 1
    b && true
    "a" + "b"
    box + box
    var mut = 1
    mut = 2
    mut += 3
    mut++ + 1
    sideEffect() + 1

    // Control flow / expectsSideEffect
    if (b) {
        1 + 2
    }
    val res = if (b) {
        1
        2
    } else {
        3
    }
    println(res)

    try {
        s.trim()
    } catch (_: Exception) {
    }

    val unitLambda: () -> Unit = {
        s.trim()
    }
    val intLambda: () -> Int = {
        1 + 2
    }
    println(unitLambda)
    println(intLambda)
}

fun testNeverReturns(s: String) {
    s.trim()
    error("boom")
}
