package cases

/**
 * [loc] is a local variable; [param] a function parameter; [lambdaLocal] a lambda's.
 */
class Locals {
    fun f(param: Int) {
        val loc = 1
        listOf(1).forEach { val lambdaLocal = it }
    }
}

/**
 * [vouched] has a public twin: a function's parameter of the same name.
 */
class Twin {
    private val vouched = 1

    fun g(vouched: Int) = vouched
}

/**
 * [twinned] has a twin in the companion, which has another qualified name.
 */
class NotTwin {
    private val twinned = 1

    companion object {
        val twinned = 2
    }
}
