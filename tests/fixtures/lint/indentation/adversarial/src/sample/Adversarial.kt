package sample

fun foo() = 1
fun bar(x: Int) = x
open class Base(val i: Int) { constructor() : this(0) }

// UAST visits these twice.
class A(val p: () -> Unit = {
    foo() + 1
        bar(1)
    foo()
}) : Base() {
    init {
        foo() + 1
            bar(2)
    }
}
// Not at all.
@JvmInline value class V(val i: Int) {
    init {
        foo() + 1
            bar(3)
    }
}
class Once(val p: Int) {
    init {
        foo() + 1
            bar(4)
    }
}

fun annotated(b: Boolean) {
    foo() + 1
        @Suppress("x") bar(5)
    foo()
}

fun labeled(b: Boolean) {
    foo() + 1
        loop@ for (i in 0..1) { }
    foo()
}

fun anon() {
    val f = fun() {
        foo() + 1
            bar(6)
        if (true)
        bar(7)
    }
}

fun lambdas(l: List<Int>) {
    l.forEach {
        if (it > 0)
        return@forEach
        foo()
    }
    l.forEach {
        foo()
        val y = 1
            y
        val z = 2
    }
    run {
        foo() + 1
            bar(8)
        return@run
    }
}

fun returns(): Int {
    val x = 1
        return x
}

fun throws() {
    val x = 1
        throw IllegalStateException()
}

fun cast(a: Any) {
    a as Int
        foo()
    a is Int
        foo()
    a in listOf(1)
        foo()
}

fun elseIf(b: Boolean, c: Boolean) {
    if (b) foo()
    else if (c)
    bar(9)
    foo()
}

fun doWhile(b: Boolean) {
    do
    foo()
    while (b)
}

class Acc {
    var v: Int = 0
        set(value) {
            field = value
                foo()
        }
    constructor(i: Int) {
        foo() + 1
            bar(10)
    }
}

fun tryCatch() {
    try {
        foo() + 1
            bar(11)
    } catch (e: Exception) {
        foo() + 1
            bar(12)
    } finally {
        foo() + 1
            bar(13)
    }
}

fun annotatedOwnLine(b: Boolean) {
    foo() + 1
    @Suppress("x")
        bar(14)
    if (b)
    @Suppress("x") bar(15)
    if (b)
    @Suppress("x")
    bar(16)
    foo() + 1
        @Suppress("x") val q = 1
}
