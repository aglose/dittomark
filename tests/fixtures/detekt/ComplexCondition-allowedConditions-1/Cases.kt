@file:Suppress("unused")

package cases.condition

// ---- detekt's own cases (ComplexConditionSpec) ----

val a = if (5 > 4 && 4 < 6 || (3 < 5 || 2 < 5)) { 42 } else { 24 } // 4

fun complexConditions() {
    while (5 > 4 && 4 < 6 || (3 < 5 || 2 < 5) && 2 % 2 == 0) {} // 5
    do { } while (5 > 4 && 4 < 6 || (3 < 5 || 2 < 5)) // 4
}

fun exactlyAllowed() {
    while (5 > 4 && 4 < 6 || (3 < 5 || 2 < 5)) {} // 4
}

fun simpleCondition(a: Int): Boolean {
    if(a == 1) {
        return true
    }
    return false
}

fun commentInCondition(a: Boolean, b: Boolean, c: Boolean): Boolean {
    return if (a && b || c /* && d */) true else false // 3
}

fun stringBeforeCondition(a: Boolean, b: Boolean, c: Boolean): Boolean {
    val op = "&&"
    return if (a && b || c) true else false // 3
}

fun genuinelyComplex(a: Boolean, b: Boolean, c: Boolean, d: Boolean): Boolean {
    return if (a && b || c && d) true else false // 4
}

// ---- where the finding is, and what counts ----

fun shapes(a: Boolean, b: Boolean, c: Boolean, d: Boolean, list: List<Boolean>) {
    if (a) print(1) // no operator at all: never reported
    if (a && b) print(2) // 2
    if (a && b && c) print(3) // 3
    if (a && b && c && d) print(4) // 4
    if (  a || b || c || d) print(5) // at the expression, not at the parenthesis
    if (
        a &&
        b &&
        c &&
        d
    ) print(6)
    if ((a && b && c && d)) print(7) // at the outer parenthesis
    if (!(a && b && c && d)) print(8)
    if (/* comment */ a && b && c && d) print(9)
    if (a and b and c and d) print(10) // infix functions are not operators
    if ((a ?: b) == (c ?: d)) print(11) // nor is the elvis
    if (list.any { it && a && b && c }) print(12) // operators in a lambda count
    if (list.any { it && a } && list.all { it || b }) print(13) // 4
    if (a && if (b && c) d else a) print(14) // the inner `if` is reported too, on its own: 3 and 2
    if (a && b) print(15) else if (a && b && c && d) print(16) // the `else if`
    if (a && "${b && c && d}".isEmpty()) print(17) // in a string template
    if (a && when { b && c -> d; else -> a }) print(18)
    while (a && b && c && d) print(19)
    do print(20) while (a && b && c && d)
    do { print(21) } while (
        a && b &&
        c && d
    )
    for (i in listOf(a && b && c && d)) print(22) // not a condition
    when {
        a && b && c && d -> print(23) // not a condition
    }
    val x = a && b && c && d // not a condition
    require(a && b && c && d) // not a condition
}

class Holder(val a: Boolean, val b: Boolean) {
    val p = if (a && b || a && b) 1 else 2

    @Suppress("ComplexCondition")
    fun suppressed() {
        if (a && b || a && b) print(1)
    }

    fun suppressedAtStatement() {
        @Suppress("ComplexCondition")
        if (a && b || a && b) print(1)
        if (a && b || a && b) print(2)
    }
}
