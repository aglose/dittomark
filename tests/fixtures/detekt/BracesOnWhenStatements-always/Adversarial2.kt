// Adversarial cases, second round: lambdas with typed or destructured parameters as branches,
// doc comments around branches, statements that are declarations.
package adversarial2

annotation class Ann

fun lambdas(x: Int) {
    val f1 = when (x) { 1 -> { y: Int -> y } else -> { (p, q): Pair<Int, Int> -> p } }
    val f2 = when (x) { 1 -> { y: Int -> y } 2 -> { { y: Int -> y } } else -> 3 }
    val f3 = when (x) { 1 -> l@{ y: Int -> y } else -> { 2 } }
    val f4 = when (x) { 1 -> @Ann { y: Int -> y } else -> { 2 } }
    val f5 = when (x) { 1 -> { -> 1 } else -> { 2 } }
    val f6 = when (x) { 1 -> { { -> 1 } } else -> 2 }
    val f7 = when (x) {
        1 -> { y: Int ->
            y
        }
        else -> { (p, q): Pair<Int, Int> -> p }
    }
}

fun docs(x: Int) {
    when (x) { 1 -> /** doc */ { println() } else -> println() }
    when (x) { 1 -> { println() } /** doc */ else -> /** doc */ println() }
    when (x) {
        1 -> {
            /** doc */
            println()
        }
        else -> println()
    }
    when (x) { 1 -> { /** doc */ } else -> println() }
    when (x) { 1 -> { /** doc */ println() } else -> { println(); println() } }
    when (x) { 1 -> /** multi
        line */ println() else -> { println() } }
}

fun declarations(x: Int) {
    when (x) { 1 -> { fun g() {} } else -> println() }
    when (x) { 1 -> { class C } else -> println() }
    when (x) { 1 -> { typealias T = Int } else -> println() }
    when (x) { 1 -> { val y = 1 } else -> { val z = 2; println(z) } }
    when (x) { 1 -> { object O } else -> println() }
    when (x) { 1 -> { fun g() {}; println() } else -> println() }
}
