class A {
    /** doc */

    companion object {
        val a = 1
    }
}

class B {
    /** doc */
    // plain

    /* block */
    companion object
}

/** top doc */

class C

/**
 * multi
 */


@Suppress("x")
object D

val e = /** doc */ object {}
val g =
    /**
     * doc
     */
    object {}

fun h() {
    /** local doc */

    class Local

    /** doc */ val o = object {}
}

enum class E4 {
    /** a */

    A,

    /**
     * b
     */
    B {
        val x = 1
    },
}

class F /* trailing */ {
} // trailing line

class G { val a = 1 } /** trailing
kdoc */ class H
