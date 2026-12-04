class EmptyKDoc {
    /**/
    val a = 1
    /***/
    val b = 2
    /** */
    /**
     */
}

class TrailingKDoc {
    val a = 1
} /** trailing
  doc */

class TrailingKDoc2 { val a = 1 } /**
 * x */

val x = 1 /** after property
 */

class WithInits {
    init {
        /**
         * doc in a block
         */
        val local = 1
    }
    val s = """
        |a

        |b
    """.trimMargin()
    val t = "a${
        1 +
        2
    }b"
}

class Outer {
    val a = object {

        val b = 1
    }; val c = object { val d = 2 }
    class In1 ; class In2
}

/** kdoc of an interface */
// line comment
@Suppress("x")
interface Annotated {
    fun f()
}

enum class E {
    A, B {
        override fun toString() = "b"
    },
    C
    ;
}

enum class E2 { X, Y; }

enum class E3 {
    X,
    /** doc of y */
    Y,
}

class TypeParams<
    T,
    R,
    >(
    val a: T,
)

class Sem; class Sem2 { }

fun local() {
    class L {

        val a = 1
    }
    val o = object : Runnable {
        override fun run() {
        }
    }
}

class Companions {
    companion object {
        val a = 1
    }
    companion object Named {
        val b = 1
    }
}

class KDocWithSections {
    /**
     * Summary
     * @constructor makes it
     * @property x the x
     * @param y the y
     */
    class Inner(val x: Int, y: Int)
}
