/** file start */
package a

/** ok */
fun a() {}

val b = 1 /** after code */
val c = 2 /** after code
 * multi line
 */
fun d() { /** after brace */ }
fun e() {
    /** ok in block */
    foo()
    foo() /** after call */
    /** followed by code */ foo()
    /** before newline */
    foo()
}

/** followed by code */ fun f() {}
/** ok */
fun g() {}

class H {
    /** ok */ val x = 1
    /** ok */
    val y = 2
    val z = 3 /** trailing */
    val w = 4

    /** last */ }

fun i(/** doc */ a: Int, b: Int /** doc */, /** doc */ c: Int) {}
val j = listOf(1 /** x */, 2)
val k = 1 /** a */ /** b */
/** a */ /** b */
val l = 1
/** at eof */