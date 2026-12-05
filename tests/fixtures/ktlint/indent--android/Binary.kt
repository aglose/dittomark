package indent.binary

fun binary(a: Int, b: Int, c: Boolean, d: Boolean) {
    val x = a +
        b
    val y = a
        + b
    val z = a +
        b +
        a
    val w = a +
    b +
            a
    val v =
        a +
            b
    val u =
        a +
        b
    val t = a +
        b *
        a
    val s = a +
        (
            b
        )
    val r = a + (
        b
    )
    val q = (
        a +
            b
    )
    val p = (
        a +
            b
        )
    val o = (a +
        b)
    val n = ((a +
        b) *
        a)
    val m = c &&
        d ||
        c
    val l = c
        && d
        || c
    val k = a to
        b
    val i = a shl
        b
    val h = a..
        b
    val f = a ..<
        b
    val e = a ==
        b
    val cc = a ===
        b
    val bb = a <
        b
    var assign = 1
    assign =
        2
    assign =
    3
    assign +=
        2
    assign = a +
        b
    assign =
        a +
            b
    foo.bar =
        1
    foo.bar = a +
        b
    foo[0] =
        1
}

fun conditions(a: Boolean, b: Boolean, c: Boolean) {
    if (a &&
        b
    ) {
        println()
    }
    if (a &&
        b) {
        println()
    }
    if (a
        && b
    ) {
        println()
    }
    if (
        a &&
        b
    ) {
        println()
    }
    if (
        a &&
            b
    ) {
        println()
    }
    if (
        a &&
        b ||
        c
    ) {
        println()
    }
    if (a &&
        b ||
        c
    ) {
        println()
    }
    if (a &&
            b ||
      c
    ) {
        println()
    }
    if (a &&
        (b ||
            c)
    ) {
        println()
    }
    if (a &&
        (
            b ||
                c
            )
    ) {
        println()
    }
    if (a &&
        (
            b ||
                c
        )
    ) {
        println()
    }
    if (!a &&
        !b
    ) {
        println()
    }
    if (a == b &&
        b == c
    ) {
        println()
    }
    if (a ==
        b
    ) {
        println()
    }
    if (foo(a) &&
        foo(
            b
        ) &&
        foo.bar
            .baz
    ) {
        println()
    }
    if (foo
            .bar
    ) {
        println()
    }
    if (foo
        .bar
    ) {
        println()
    }
    if (a is Any &&
        b !is Any
    ) {
        println()
    }
    if (a ?: b &&
        c
    ) {
        println()
    }
    if (a
        ?: b
    ) {
        println()
    }
    if (a in
        b
    ) {
        println()
    }
    while (a &&
        b
    ) {
        println()
    }
    while (
        a &&
        b
    ) {
        println()
    }
    while (
        a &&
            b
        ) {
        println()
    }
    do {
        println()
    } while (a &&
        b
    )
    do {
        println()
    } while (
        a &&
        b
    )
    for (i in a ..
        b
    ) {
        println()
    }
    for (i in
        list
    ) {
        println()
    }
    for (
        i in list
    ) {
        println()
    }
    for (
        i
        in
        list
    ) {
        println()
    }
    for ((k, v) in
        map
    ) {
        println()
    }
    for (
        (
            k,
            v,
        ) in map
    ) {
        println()
    }
    val x = if (a &&
        b
    ) {
        1
    } else {
        2
    }
    when {
        a &&
            b -> 1
        a ||
        b -> 2
    }
    val y = a && if (b &&
        c
    ) {
        true
    } else {
        false
    }
}

fun unary(a: Int, b: Boolean) {
    val x = -
        a
    val y = !
        b
    val w = a!!
    val u = -(
        a
    )
    val t = !(
        b
        )
    val s = !foo(
        b
    )
    val r = foo!!(
        b
    )
    val q = foo!![
        0
    ]
}

fun elvis(a: String?, b: String?) {
    val x = a ?: b ?: ""
    val y = a
        ?: b
        ?: ""
    val z = a ?: b
        ?: ""
    val w = a ?:
        b ?:
        ""
    val v = a
        ?: (
            b
        )
    val u = a ?: return
    val t = a
        ?: throw IllegalStateException(
            "x"
        )
    val s = a + b
        ?: ""
    val r = a
        + b
        ?: ""
    val q = a ?: b +
        ""
    foo(
        a
            ?: b,
        a ?:
            b,
        a
        ?: b,
    )
    return a
        ?: b
        ?: ""
}
