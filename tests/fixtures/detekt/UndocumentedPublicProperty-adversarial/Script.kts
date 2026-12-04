println("a statement first")

/**
 * Doc.
 * @deprecated no
 */
fun documented() = 1

fun undocumented() = 2

val undocProp = 3

/** Has doc. */
private val privDocProp = 5

/** Has doc. */
private fun privDocFun() = 6

class ScriptClass(val p: Int, q: Int) {
    fun member() = 1
    val memberProp = 2
    private val hidden = 3
}

/**
 * [hidden], [inner] and [local].
 */
class Referencing {
    private val hidden = 1
    private val inner = object {
        val x = 1
    }
}

object ScriptObject {
    fun objFun() = 1
    /** Doc */
    private val inObject = 1
}

interface ScriptInterface {
    fun i()
}

fun outer() {
    fun inner() = 1
    val local = 2
    class LocalClass {
        fun inLocal() = 1
    }
}

/** Missing end */
fun noEnd() = 1

/**
 * @param x a param
 * @param y missing
 */
fun outdated(x: Int) = x

enum class E { A, B }

val lambdaHolder = run {
    fun inLambda() = 1
    val inLambdaProp = 2
    class InLambda {
        val prop = 1
    }
    inLambda()
}

val (d1, d2) = 1 to 2

val anonymous = fun() = 1
