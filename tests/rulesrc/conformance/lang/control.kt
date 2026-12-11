// if / when (subject, no subject, `is`, `in`, several conditions, subject variable, guards),
// for over ranges / lists / strings / maps (destructuring, entries), `withIndex`, while,
// do-while, labelled break / continue.
// The IR is built by hand in src/rulesrc/eval_conformance.rs (`control`).

fun classify(x: Any?): String = when (x) {
    null -> "null"
    0, 1 -> "small"
    is Int -> if (x < 0) "negative" else "int"
    is String -> "string $x"
    else -> "other"
}

fun grade(n: Int): String = when {
    n >= 90 -> "A"
    n >= 80 -> "B"
    else -> "C"
}

fun ranges(n: Int): String = when (n) {
    in 1..9 -> "digit"
    !in 0..99 -> "big"
    else -> "two"
}

fun guarded(x: Any): String = when (x) {
    is Int if x > 10 -> "big int"
    is Int -> "int"
    else -> "other"
}

fun main() {
    println(classify(null))
    println(classify(1))
    println(classify(-5))
    println(classify(42))
    println(classify("hi"))
    println(classify(2.5))
    println(grade(95))
    println(grade(85))
    println(grade(10))
    println(ranges(5))
    println(ranges(50))
    println(ranges(500))
    println(ranges(-1))
    println(guarded(11))
    println(guarded(3))
    println(guarded("x"))
    for (i in 0 until 3) println("u$i")
    for (i in 1..10) {
        if (i % 2 == 0) continue
        if (i > 7) break
        println("odd $i")
    }
    outer@ for (i in 1..3) {
        for (j in 1..3) {
            if (j == 2) continue@outer
            if (i == 3) break@outer
            println("$i,$j")
        }
    }
    var n = 0
    while (n < 3) {
        println("w$n")
        n++
    }
    do {
        println("d$n")
        n--
    } while (n > 1)
    for (ch in "héy") println(ch)
    val m = mutableMapOf("a" to 1, "b" to 2)
    for ((k, v) in m) println("$k=$v")
    for (e in m) println(e)
    val list = listOf(10, 20, 30)
    for ((idx, v) in list.withIndex()) println("$idx:$v")
    val x = if (n > 0) "pos" else "nonpos"
    println(x)
    val y = when (val z = n * 10) {
        10 -> "ten $z"
        else -> "other $z"
    }
    println(y)
    for (i in 5 downTo 1 step 2) println("down $i")
}
