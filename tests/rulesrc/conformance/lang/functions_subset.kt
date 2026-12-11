// functions.kt without an anonymous function (`fun(x: Int): Int { … }` is not lowered).
// Default and named arguments, recursion, extension functions, non-local `return` out of an
// inline lambda, `return@label`, closures that keep and mutate state, function values,
// callable references, local functions (recursive, mutating the enclosing frame), anonymous
// functions, scope functions, non-local `break` / `continue` out of an inline lambda.
// The IR is built by hand in src/rulesrc/eval_conformance.rs (`functions`).

fun greet(name: String, greeting: String = "Hello", punct: String = "!"): String = "$greeting, $name$punct"

fun fib(n: Int): Int = if (n < 2) n else fib(n - 1) + fib(n - 2)

fun String.shout(): String = "$this!!"

fun firstEven(xs: List<Int>): Int? {
    xs.forEach { if (it % 2 == 0) return it }
    return null
}

fun labeled(xs: List<Int>): Int {
    var sum = 0
    xs.forEach {
        if (it > 2) return@forEach
        sum += it
    }
    return sum
}

fun counter(): () -> Int {
    var c = 0
    return {
        c++
        c
    }
}

fun apply2(f: (Int) -> Int, x: Int): Int = f(f(x))

fun twice(x: Int) = x * 2

fun loopOut(xs: List<Int?>): String {
    var out = ""
    for (x in xs) {
        val v = x ?: run {
            out += "n"
            continue
        }
        if (v > 5) break
        xs.forEach { if (it == v) return@forEach }
        out += v
    }
    return out
}

fun unitBody() {
    println("in unitBody")
}

fun main() {
    println(greet("Ann"))
    println(greet("Bob", "Hi"))
    println(greet("Cy", punct = "?"))
    println(greet(greeting = "Yo", name = "Di"))
    println(fib(15))
    println("hey".shout())
    println(firstEven(listOf(1, 3, 4, 6)))
    println(firstEven(listOf(1, 3)))
    println(labeled(listOf(1, 2, 3, 4)))
    val c1 = counter()
    val c2 = counter()
    println(c1())
    println(c1())
    println(c2())
    println(apply2({ it + 3 }, 1))
    println(apply2(::twice, 5))
    var total = 0
    fun add(n: Int) {
        total += n
    }
    add(3)
    add(4)
    println(total)
    println("abc".let { it + "d" })
    println(run { 5 + 5 })
    fun fact(n: Int): Long = if (n <= 1) 1L else n * fact(n - 1)
    println(fact(20))
    println(listOf(1, 2, 3).map { it * it })
    println(loopOut(listOf(1, null, 2, 9, 3)))
    println(unitBody())
    val lazyLocal by lazy {
        println("init lazyLocal")
        "LL"
    }
    println("before")
    println(lazyLocal)
    println(lazyLocal)
}
