// Adversarial cases, second round: lambdas with typed or destructured parameters as branches,
// doc comments around branches, statements that are declarations.
package adversarial2

annotation class Ann

fun lambdas(a: Boolean, b: Boolean) {
    val f1 = if (a) { x: Int -> x } else { (p, q): Pair<Int, Int> -> p }
    val f2 = if (a) { x: Int -> x } else if (b) { x: Int -> x + 1 } else { x: Int -> x + 2 }
    val f3 = if (a) l@{ x: Int -> x } else { x: Int -> x }
    val f4 = if (a) @Ann { x: Int -> x } else { x: Int -> x }
    val f5 = if (a) { -> 1 } else { 2 }
    val f6 = if (a) {
        x: Int -> x
    } else {
        (p, q): Pair<Int, Int> -> p
    }
}

fun docs(a: Boolean, b: Boolean) {
    if (a) /** doc */ { println() } else println()
    if (a) { println() } /** doc */ else /** doc */ println()
    if (a) {
        /** doc */
        println()
    } else println()
    if (a) { /** doc */ } else println()
    if (a) { /** doc */ println() } else { println(); println() }
}

fun declarations(a: Boolean) {
    if (a) { fun g() {} } else println()
    if (a) { class C } else println()
    if (a) { typealias T = Int } else println()
    if (a) { val x = 1 } else { val y = 2; println(y) }
    if (a) { object O } else println()
    if (a) { fun g() {}; println() } else println()
}
