// A script's top-level destructuring declaration is a statement of the script's block.
data class Six(val a: Int, val b: Int, val c: Int, val d: Int, val e: Int, val f: Int)
val six = Six(1, 2, 3, 4, 5, 6)

val (a, b, c, d, e, f) = six
/** doc */
val (a1, b1, c1, d1, e1, f1) = six
// plain
val (a2, b2, c2, d2, e2, f2) = six
val (a3, b3, c3, d3, e3) = six
@Suppress("DestructuringDeclarationWithTooManyEntries")
val (a4, b4, c4, d4, e4, f4) = six
listOf(six).forEach { (a, b, c, d, e, f) -> println(a) }
class InScript {
    val (a, b, c, d, e, f) = six
    fun m() { val (a, b, c, d, e, f) = six }
}
fun inFun() { val (a, b, c, d, e, f) = six }
