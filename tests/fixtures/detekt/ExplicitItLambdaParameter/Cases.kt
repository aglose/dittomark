package cases

fun f1() {
    val digits = 1234.let { it -> listOf(it) }
}

fun f2() {
    val lambda = { it: Int -> it.toString() }
}

fun f3() {
    val lambda = { value: Int -> value.toString() }
}

fun f4a(): (Int) -> Int {
    return { value: Int -> value.inc() }::invoke
}

fun f4b(): (((Int) -> Int) -> Unit) -> (Int) -> Int {
    return { value: Int -> value.inc() }::also
}

fun f5(): (Int) -> Int {
    return ({ value: Int -> value.inc() })::invoke
}

fun f6() {
    val lambda = { i: Int -> i.toString() }
    val digits = 1234.let { lambda(it) }.toList()
    val flat = listOf(listOf(1), listOf(2)).flatMap { it }
}

fun f7() {
    val lambda = { it: Int, that: String -> it.toString() + that }
}

fun f8(xs: List<Pair<Int, Int>>) {
    xs.map { (it, b) -> it + b }
    xs.map { `it` -> it.first }
    xs.map { it: Pair<Int, Int> -> it.first }
    xs.map label@{ it -> it.first }
    xs.map(
        { it -> it.first }
    )
    xs.map { it ->
        listOf(it).map { it -> it.second }
    }
    xs.map { -> 1 }
    xs.map { _ -> 1 }
    xs.map(fun(it: Pair<Int, Int>): Int { return it.first })
    val a = (@Suppress("x") { it: Int -> it })
    val b: (Int) -> Int = { it
        -> it }
}

@Suppress("ExplicitItLambdaParameter")
fun suppressed(xs: List<Int>) {
    xs.map { it -> it + 1 }
}

fun suppressedInside(xs: List<Int>) {
    @Suppress("ExplicitItLambdaParameter")
    val ys = xs.map { it -> it + 1 }
    val zs = xs.map(@Suppress("ExplicitItLambdaParameter") { it -> it + 1 })
}
