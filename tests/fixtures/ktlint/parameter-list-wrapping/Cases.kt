package cases

fun a(x: Int,
    y: Int) {}

fun b(
    x: Int, y: Int,
) {}

fun c(x: Int, y: Int) {}

fun d() {}

fun e( ) {}

fun f
    (x: Int) {}

fun g(@Ann x: Int) {}

class H(x: Int,
    y: Int)

class I {
    constructor(x: Int,
        y: Int)
}

val j = listOf(1).map { a,
    b -> a }

val k = foo(1) { a,
    b -> a }

fun l() {
    foo(1)
    { a,
        b -> a }
}

val m: (Int,
    String) -> Unit = { _, _ -> }

val n: ((Int, String, Long, Double, Float, Short, Byte, Char, Boolean, Any) -> Unit)? = null

fun o(veryLongParameterNameNumberOne: Int, veryLongParameterNameNumberTwo: String, three: Long) {}

fun p /** doc */ (x: Int) {}

fun q /* a *//* b */(x: Int) {}

fun r(
    /** doc */ x: Int, y: Int
) {}

val s = try {
    1
} catch (e: Exception
) {
    2
}

fun <T,
    R> t(a: T, b: R) {}

var u: Int = 0
    set(value
    ) {}


fun v(veryLongParameterNameNumberOne: Int, veryLongParameterNameNumberTwo: String, three: Long, four: Int) {}
