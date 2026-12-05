package cases

val a = foo(
    1,
) + bar(
    2,
)

val b = 1 + 2

val c = x &&
    y || z

val d = (x ||
    y) && z

val e = foo(
    1,
) + /* c */ bar

val f = foo(
    1,
) + // c
    bar

val g = 1 + 2 +
    3 * 4

val h = a == foo(
    1,
)

val i = foo(
    1,
) * 2 - 3 / 4
