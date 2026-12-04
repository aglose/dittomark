package p

fun f(x: Int, b: Boolean): Int {
    val a = when (x) { 1 -> 1; else -> 2 }
    val c = when { b -> 1 else -> 2 }
    val d = when (x) { 1, 2 -> 1; else -> 2 }
    val e = when (x) { else -> 2; 1 -> 1 }
    val g = when (x) { 1 -> 1; 2 -> 2 }
    val h = when (x) { 1 -> 1; else -> 2; }
    val i = when (val y = x) { 1 -> y; else -> 2 }
    val j = when (x) { is Int -> 1; else -> 2 }
    val k = when (x) { in 1..2 -> 1; else -> 2 }
    val l = when (x) { 1 -> when (x) { 2 -> 2; else -> 3 }; else -> 2 }
    val n = when (x) { 1, -> 1; else -> 2 }
    val q = when (x) { 1 if b -> 1; else -> 2 }
    val t = @Suppress("x") when (x) { 1 -> 1; else -> 2 }
    val u = when (x) {
        // comment
        1 -> 1
        /** doc */
        else -> 2
    }
    val w = when (x) { 1 -> {}; else -> {} }
    val z = when { else -> 1; b -> 2 }
    when (x) { 1 -> {} else -> {} }
    return when (x) { 1 -> 1; else -> 2 }
}
val top = when (1) { 1 -> 1; else -> 2 }
class C(val p: Int = when (1) { 1 -> 1; else -> 2 }) {
    init { when { true -> 1 else -> 2 } }
    val q get() = when { true -> 1 else -> 2 }
}
