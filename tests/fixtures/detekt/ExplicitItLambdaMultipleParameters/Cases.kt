package cases

fun f1() {
    val flat = listOf(listOf(1), listOf(2)).mapIndexed { index, it -> it + index }
}

fun f2() {
    val lambda = { it: Int, that: String -> it.toString() + that }
}

fun f3(): (Int, Int) -> Int {
    return { value: Int, a: Int -> (value + a).inc() }::invoke
}

fun f4(): (Int, Int) -> Int {
    return { it: Int, a: Int -> (it + a).inc() }::invoke
}

fun f5() {
    val lambda = { i: Int -> i.toString() }
    val digits = 1234.let { lambda(it) }.toList()
    val flat = listOf(listOf(1), listOf(2)).flatMap { it }
}

fun f6() {
    val digits = 1234.let { it -> listOf(it) }
}

fun f7(xs: Map<Int, Pair<Int, Int>>) {
    // A destructuring parameter counts as a parameter, though it has no name.
    xs.forEach { (a, b), it -> println(a + b + it) }
    xs.map { (it, b) -> it + b.first }
    xs.forEach { (it, b), c -> println(it + b + c.first) }
    xs.forEach { `it`, that -> println(it + that.first) }
    xs.forEach { _, it -> println(it) }
    xs.forEach { it, _ -> println(it) }
    xs.forEach { a, b -> listOf(a).map { it -> it + b.first } }
    xs.forEach { a, it -> listOf(a).forEachIndexed { it, b -> println(it + b) } }
    xs.forEach label@{ a, it -> println(a + it.first) }
    xs.forEach(
        { a, it -> println(a + it.first) }
    )
    xs.forEach(fun(it: Int, b: Pair<Int, Int>) { println(it + b.first) })
    val nested = { it: Int, x: Int ->
        { x: Int, it: Int -> it + x }
    }
}

@Suppress("ExplicitItLambdaMultipleParameters")
fun suppressed(xs: Map<Int, Int>) {
    xs.forEach { a, it -> println(a + it) }
}
