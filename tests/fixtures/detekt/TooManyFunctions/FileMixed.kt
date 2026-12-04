package fixtures.toomanyfunctions

// Extension, private, generic and anonymous-holding declarations.
fun g0() = Unit
fun g1() = Unit
fun g2() = Unit
fun g3() = Unit
fun g4() = Unit
fun g5() = Unit
private fun String.ext() = Unit
internal fun <T> T.gen() = Unit
val prop = fun() = Unit
val prop2 get() = 1
class InFile {
    fun notTopLevel() = Unit
}
fun h0() = Unit
fun h1() = Unit
fun h2() = Unit
fun h3() = Unit
