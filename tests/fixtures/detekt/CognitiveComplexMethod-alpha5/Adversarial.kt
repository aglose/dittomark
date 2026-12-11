package p

fun emptyThen(a: Boolean) {
    if (a) else println()
}

fun emptyThenSemi(a: Boolean) {
    if (a) ; else println()
}

fun emptyThenExpr(a: Boolean): Int {
    val x = if (a) else 1
    return 0
}

fun whenIfElse(x: Int, a: Boolean) {
    when (x) {
        1 -> if (a) print(1)
        else -> print(0)
    }
}

fun annotatedBranch(x: Int) {
    when (x) {
        1 -> @Suppress("x") { print(1) }
        2 -> l@{ print(2) }
        else -> {}
    }
    if (x > 1) @Suppress("x") { print(1) } else l@{ print(2) }
}

fun typedLambdaBranch(x: Int) {
    when (x) {
        1 -> { y: Int -> if (y > 0) print(y) }
        2 -> { (a, b): Pair<Int, Int> -> if (a > b) print(a) }
        else -> print(0)
    }
}

fun superRec(x: Int): Int = super.hashCode() + superRec(x)

class C : Base() {
    override fun f(x: Int): Int {
        super.f(x)
        this.f(x)
        this@C.f(x)
        f(x).f(x)
        return f(x = x)
    }
    fun g(vararg xs: Int) {
        g(1, 2, 3)
        g()
        g(*xs)
    }
    fun h(block: () -> Unit) {
        h {}
        h({})
        h(block)
        `h`(block)
        h<Int>(block)
    }
}

open class Base { open fun f(x: Int): Int = x }

fun labels(xs: List<Int>) {
    xs.forEach { if (it > 0) return@forEach }
    loop@ for (x in xs) {
        for (y in xs) {
            if (y > x) continue@loop
            if (y < x) break@loop
        }
    }
}

fun bins(a: Boolean, b: Boolean, c: Boolean) {
    val x = a && b || c && (a || b)
    val y = (a && b) && c
    var z = false
    z = a && b
    z = a || listOf(1).any { b && c }
    val q = a == (b && c)
    val r = a !in setOf(b && c)
    val s = x?.let { a || b } ?: (c && a)
}

fun elseAnnotatedIf(a: Boolean, b: Boolean) {
    if (a) {
    } else @Suppress("x") if (b) {
    } else (if (a) 1 else 2)
}

fun tryCatch(a: Boolean) {
    try {
        if (a) {}
    } catch (e: Exception) {
        if (a) {}
    } catch (e: Throwable) {
        while (a) {}
    } finally {
        if (a) {}
    }
}

val anon = /* c */ fun(a: Boolean) { if (a) { if (a) {} } }

val anon2 = fun(a: Boolean): Int { if (a) return 1; return (fun(): Int { return 1 })() }

fun localFuns(a: Boolean) {
    fun inner() { if (a) {} }
    val o = object {
        fun g() { if (a) {} }
        val p = a && run { if (a) 1 else 2 } > 0
    }
    class L {
        fun h() { if (a) { while (a) {} } }
        val v: Int get() { if (a) return 1; return 2 }
    }
}

fun doWhile(a: Boolean) {
    do while (a)
    do {
        if (a) break
    } while (a)
}

fun whenNested(x: Int) = when (when (x) { 1 -> 2; else -> 3 }) {
    2 -> when { x > 1 -> 1; else -> 0 }
    else -> 0
}

fun `back ticked`(a: Boolean) { if (a) `back ticked`(a) }

fun String.ext(a: Boolean) { if (a) ext(a); this.ext(a); "".ext(a) }

fun gen(a: Boolean) { gen<Int>(a) }
fun <T> gen2(a: T) { gen2<Int>(1); gen2(a) }
