package cases

class Bar(val bar: Boolean, val baz: Boolean)

fun several(foo: Boolean, baz: Boolean) {
    if (foo || baz || foo) {
        //TODO
    }
}

fun noReportMath(foo: Boolean, baz: Int, bar: Bar) {
    if (baz < 10 || foo || bar.bar || baz > 10) {
        //TODO
    }
}

fun reportMath(foo: Boolean, baz: Int, bar: Bar) {
    if (baz < 10 || foo || bar.bar || baz > 10 || baz < 10) {
        //TODO
    }
}

fun differentOperators(foo: Boolean, baz: Boolean) {
    if (foo || baz && foo) {
        //TODO
    }
}

fun differentOperatorsOther(foo: Int, baz: Boolean) {
    if (foo < 5 || baz && foo > 5) {
        //TODO
    }
}

fun differentOperatorsReport(foo: Boolean, baz: Boolean) {
    if (foo || baz && baz) {
        //TODO
    }
}

fun fooOrFoo(foo: Boolean) {
    if (foo || foo) {
        //TODO
    }
}

fun objects(bar: Bar) {
    if (bar.bar || bar.baz || bar.bar) {
        //TODO
    }
    if (bar.bar || bar.bar) {
        //TODO
    }
    if (bar.bar && bar.bar) {
        //TODO
    }
}

fun comparisons(foo: Int, bar: Int) {
    if (foo > 1 && foo > 1) {
        //TODO
    }
    if (foo> 1 && foo >1) {
        //TODO
    }
    if (foo > bar || foo > 1) {
        //TODO
    }
}

fun single(foo: Boolean) {
    if (foo) {
        //TODO
    }
}

fun inFilter(list: List<Int>) {
    list.filter { it > 1 || it > 1 }
}

fun inWhen(foo: Boolean, bar: Boolean) {
    when {
        foo || foo -> {
        }
    }
    when {
        foo || bar || foo -> {
        }
    }
}

fun pair() {
    1 to 1
}

fun shapes(a: Boolean, b: Boolean, c: Boolean, x: Int, s: String?) {
    // Parentheses make their own chains.
    val p1 = (a || b) || a
    val p2 = (a || a) || b
    val p3 = (a || b) || (a || b)
    val p4 = a || (b || a)
    val p5 = (a) || a
    val p6 = (a || b) && (a || b)
    // Mixed operators: each run of one operator is its own chain.
    val m1 = a && b || a && b
    val m2 = a && b || b && a
    val m3 = a || b && c || a
    val m4 = a && a || b
    val m5 = a || b && c && b
    val m6 = a && b || c || a && b || c
    // Whitespace, line breaks and comments.
    val w1 = x > 1 ||
        x  >  1
    val w2 = x > 1 || x > /* one */ 1
    val w3 = s?.isEmpty() == true || s ?. isEmpty() == true
    val w4 = "a b" == s || "ab" == s
    val w5 = foo(1, 2) || foo(1,2)
    val w6 = foo(1, 2) ||
        foo(
            1,
            2,
        )
    val w7 = a ||	a
    // Other operators are not looked at.
    val o1 = x + x
    val o2 = x == x
    val o3 = a or a
    val o4 = a and a
    val o5 = s ?: s
    // Negation and constants.
    val n1 = !a || !a
    val n2 = a || !a
    val n3 = true || true
    val n4 = a || true || b || true
    // Long chains.
    val l1 = a || b || c || x > 1 || x > 2 || x > 3 || x > 4 || x > 5 || x > 6 || x > 7 || x > 8 || x > 9 || x > 10 || x > 11 || x > 12 || x > 13 || x > 14 || x > 15 || x > 16 || x > 17 || x > 18 || x > 16
    val l2 = a || b || c || x > 1 || x > 2 || x > 3 || x > 4 || x > 5 || x > 6 || x > 7 || x > 8 || x > 9 || x > 10 || x > 11 || x > 12 || x > 13 || x > 14 || x > 15 || x > 16 || x > 17 || x > 18 || x > 19
    // Nested expressions with their own chains.
    val d1 = foo(if (a || a) 1 else 2, 3) || b
    val d2 = listOf(a).any { it && it } || listOf(a).any { it && it }
    // A chain as a statement, a return value, an argument.
    require(a && b && a)
    while (a && b && a) {
    }
    do {
    } while (b || b)
}

fun foo(a: Int, b: Int): Boolean = a == b || b == a || a == b

fun returned(a: Boolean): Boolean {
    return a ||
        a
}
