// Adversarial cases: odd negations, odd calls, odd lambda arguments.
package adversarial

annotation class Ann(val v: Boolean)
open class Base(val b: Boolean)
class NonEmpty
fun nonX() = true
fun isNotX(): () -> Boolean = { true }

fun negations(list: List<Boolean>) {
    list.none { !!it }
    list.none { it!! }
    list.none { !it!! }
    list.none { "${!it}" }
    list.none { "$it" != "" }
    list.none { /** [isNotEmpty] */ it }
    list.none { @Ann(!true) it }
    list.none { object : Base(!it) {}.b }
    list.none { object : Base(nonX()) {}.b }
    list.none { (@Ann(nonX()) it) }
    list.none { NonEmpty() == it }
    list.none { isNotX()() }
    list.none { ::nonX.invoke() }
    list.none { it.not().not() }
    list.none { it.not () }
    list.none { it == !it }
    list.none { it xor !it }
    list.none { -1 != +1 }
}

fun lambdaArguments(list: List<Boolean>, s: String?) {
    list.none l@{ !it }
    list.none @Ann(true) { !it }
    list.none() { !it }
    list.none({ !it })
    s?.takeUnless { it != "" }
    s!!.takeUnless { it != "" }
    s.takeUnless<String?> { it != "" }
    list.`none` { !it }
    (list.none) { !it }
    list.none { list.none { !it } }
    list.none { x -> list.none { y -> x != y } }
    list.none(fun(it: Boolean) = !it)
    list.none { it }.not()
}

class InClass(val list: List<Boolean>) {
    val p = list.none { !it }
    init { list.none { !it } }
    fun d(x: Boolean = list.none { !it }) = x
    companion object { fun c(l: List<Boolean>) = l.none { !it } }
}

fun Int.ext() = takeUnless { it != 0 }
