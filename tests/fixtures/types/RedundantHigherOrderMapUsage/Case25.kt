package c25

fun f(l: List<Int>) {
    l.map(fun(x: Int) = x)
    l.map(::println)
    l.map({ it })
    l.map(({ it }))
    l.map(lbl@{ it })
    l.map(transform = { it })
    l.map() { it }
    l.map @Suppress("x") { it }
    l.map { (a) -> a }
}
