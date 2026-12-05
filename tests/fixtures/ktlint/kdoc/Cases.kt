/** dangling at the top */

/** ok on class */
class A(
    /** ok on property parameter */
    val a: Int,
    /** ok on parameter */ b: Int,
    c: Int /** after */,
) {
    /** ok on function */
    fun f() {
        /** in a block */
        foo()
        /** ok on local property */
        val x = 1
        /** ok on local function */
        fun local() {}
        /** ok on local class */
        class L
        val y = /** inside expression */ 2
        foo(/** in argument */ 1)
        if (x > 1) /** in then */ foo()
        return /** after return */
    }

    /** dangling in class body at the end */
}

/** ok on object */
object O {
    /** ok on property */
    val p = 1

    /** ok on init? */
    init {
    }

    /** ok on companion */
    companion object {
        /** ok on const */
        const val C = 1
    }

    /** ok on secondary constructor */
    constructor(a: Int) : this() {}

    /** ok on accessor? */
    val q: Int
        /** on getter */
        get() = 1

    /** ok on typealias in class? */
    typealias X = Int
}

/** ok on typealias */
typealias T = Int

enum class E {
    /** ok on entry */
    ONE,

    /** ok on entry two */
    TWO(1),
    ;

    /** dangling after entries */
}

/** ok on interface */
interface I {
    /** ok */
    fun g()
}

/** first doc */
/** second doc, first is dangling */
fun h() {}

/** doc */
@Suppress("x")
fun i() {}

@Suppress("x")
/** doc after annotation */
fun j() {}

@Suppress("x") /** doc between */ fun k() {}

/** doc */ fun l() {}

fun m(/** ok before param */ a: Int, b: Int /** after param */) {}

fun n() {
    val lambda = { /** doc in lambda */ foo() }
    val lambda2 = {
        /** doc in lambda block */
        foo()
    }
    val lambda3 = { /** doc on param */ a: Int -> a }
    val lambda4 = { a: Int -> /** doc after arrow */ a }
    val lambda5 = { /** doc in empty lambda */ }
    val lambda6 = { a: Int -> a /** doc after last */ }
    val lambda7 = {
        foo()
        /** doc before last */
        foo()
    }
    val lambda8 = { /** doc one */ /** doc two */ val z = 1 }
    when (1) {
        /** doc in when */
        1 -> foo()
        2 -> /** doc after arrow */ foo()
    }
    try {
        /** doc in try */
        foo()
    } catch (/** doc in catch */ e: Exception) {
    }
    for (/** doc in for */ x in listOf(1)) {}
    val o = object {
        /** ok in object literal */
        val z = 1
    }
}

val prop = 1 /** trailing doc */
val prop2 = 2
/** doc before eof */
