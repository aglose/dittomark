fun f(list: List<Int>) {
    list.forEach { if (it > 0) return@forEach }
}
list.forEach { return@forEach }
if (a && b) println()
val x = run { fun local() { if (a) {} }; 1 }
class K {
    fun m() { if (a || b) {} }
}
interface I { fun a(); val b: Int }
object O
val o = object { fun g() {} }
outer@ while (true) { break@outer }
