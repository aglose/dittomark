package cases

fun whens(x: Int): Int {
    when (x) {}
    when (x) {
    }
    when {}
    when { /* c */ }
    when (x) { // c
    }
    when (x) { 1 -> {} }
    when (x) { else -> {} }
    when (val y = x) {}
    val z = when (x) {}
    when (x) { 1 -> when (x) {} else -> when {} }
    when (x)
    {
    }
    @Suppress("x") when (x) {}
    l@ when (x) {}
    foo(when (x) {})
    return when (x) {}
}

fun expression(x: Int) = when (x) {}

val inLambda = { x: Int -> when (x) {} }
