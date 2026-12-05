package cases

val a = listOf(1).
    map { it }

val b = listOf(1)?.
    map { it }

val c = x ?:
    y

val d = x ?: // comment
    y

val e = x ?: /* c */
    y

val f = (1
    * 2)

val g = (a
    * b)

val h = (foo()
    / 2)

val i = (true
    && false)

val j = (true
    || false)

val k = (1
    + 2)

val l = 1 +
    -2

val m = foo(
    *arrayOf(1),
)

val n = listOf(
    1,
    -2,
)

val o = ((1)
    % 2)

val p = if (x) 1 else
    -1

val q = ("a"
    + "b")

val r = a.b
    .c

val s = foo(a,
    *b)
