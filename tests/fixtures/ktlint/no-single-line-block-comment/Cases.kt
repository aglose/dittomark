/* file start */
package a

/* before import */
import kotlin.math.abs /* trailing import */

/** doc comments are not block comments */
fun f() {
    val a = 1 /* one line */
    val b = 2 /* two
    lines */
    val c = /* inside */ 3
    val d = 4 /* a */ /* b */
    val e = 5 /* a */ // b
    val g = 6 /* a */
    /* alone */
    /*
     * multi
     */
    /**/
    /***/
    foo(/* x */)
    foo(/* x */
        1)
    foo(1, /* x */ 2)
    foo(1 /* x */)
    return /* r */
}

class C { /* open */
    val x = 1 /* trailing */
    /* last */ }

val y = 1 /* before eof */
