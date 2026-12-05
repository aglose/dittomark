package o1

interface Base {
    fun six(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int)
    fun five(a: Int, b: Int, c: Int, d: Int, e: Int)
}

class Impl : Base {
    override fun six(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) {}
    override fun five(a: Int, b: Int, c: Int, d: Int, e: Int) {}
    fun seven(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int) {}
    fun defaults(a: Int = 1, b: Int = 2, c: Int = 3, d: Int = 4, e: Int = 5, f: Int = 6) {}
    private fun mixed(a: Int, b: Int = 2, c: Int, d: Int = 4, e: Int, f: Int = 6) {}
}

fun top(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) {}
fun top5(a: Int, b: Int, c: Int, d: Int, e: Int) {}
fun String.ext(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) {}
fun <T, R> generic(a: T, b: List<T>, c: Map<T, R>, d: (T) -> R, e: T.() -> Unit, f: suspend (T, R) -> Unit) {}
fun nullable(a: Int?, b: String?, c: List<Int>?, d: (() -> Unit)?, e: Array<out Any>?, f: Pair<Int, String>?) {}
fun vararged(a: Int, b: Int, c: Int, d: Int, e: Int, vararg f: String) {}
fun crossinlined(a: Int, b: Int, c: Int, d: Int, e: Int, crossinline f: () -> Unit) {}
fun `back ticked`(`a b`: Int, b: Int, c: Int, d: Int, e: Int, `f`: Int) {}
fun spaced(a: Int,
           b: Int,
           c: Int,
           d: Int,
           e : Int,
           f :   Map< String ,   Int >) {}
fun commented(a: Int, /* c */ b: Int, // line
              c: Int, d: Int, e: Int, f: @Suppress("x") Int) {}
fun expressionBody(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) = a + b
fun withReceiverType(a: Int, b: Int, c: Int, d: Int, e: Int, f: java.util.Locale) {}
fun useSite(@Deprecated("x") a: Int, b: Int, c: Int, d: Int, e: Int, @Suppress("y") f: Int) {}

@Suppress("LongParameterList")
fun suppressed(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) {}

@Suppress("detekt.LongParameterList")
fun suppressedPrefix(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) {}

class Outer {
    @Suppress("LongParameterList")
    fun suppressedInClass(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) {}
}
