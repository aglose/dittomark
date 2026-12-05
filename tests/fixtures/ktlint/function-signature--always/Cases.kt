package cases

fun a(x: Int, y: Int) {}

fun b(
    x: Int,
) {}

fun c( x: Int ,  y: Int ) {}

fun d( ) {}

fun e(x: Int){}

fun f(x: Int)
{}

fun g(x: Int) =
    x

fun h(x: Int) = x + someVeryLongFunctionName(x) + anotherVeryLongFunctionName(x) + more

fun i(someVeryLongParameterNameNumberOne: Int, someVeryLongParameterNameNumberTwo: Int) = 1

fun j(
    x: Int,
    y: Int,
) =
    x

fun k(
    x: Int,
    y: Int,
): Int = x

fun l(@Ann x: Int) {}

fun m(x: Int /* c */) {}

fun n(x: Int) = """
    raw
""".trimIndent()

fun o(x: Int) =
    """
    raw
    """.trimIndent()

class P {
    fun q(x: Int,
          y: Int) {}

    abstract fun r(x: Int, y: Int)

    private
    fun s(x: Int) = 1
}

context(A)
fun t(x: Int) {}

fun u(x: Int) = listOf(1)
    .map { it }

fun v(x: Int) =
    @Suppress("x")
    foo()

fun w(x: Int) =1
