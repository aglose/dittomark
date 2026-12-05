package cases

val a = foo(1, 2,
    3)

val b = foo(
    1, 2, 3,
)

val c = foo(1, 2, 3)

val e = foo(1, bar(
    2,
))

val f = foo(1, a +
    b)

val g = foo(1, listOf(1).map {
    it
})

val h = foo(1, /* c */ 2,
    3)

val i = foo(1, // c
    2)

val j = foo(x = 1,
    y = 2)

val k = foo(x
    = 1, y = 2)

val l = foo( )

val m = foo(1, 2, 3, 4, 5, 6, 7, 8, 9,
    10)

val n = foo(1, 2, 3, 4, 5, 6, 7, 8,
    9)

val o = fooWithAVeryLongName(someArgumentNumberOne, someArgumentNumberTwo, someArgumentNumberThree, someArgumentFour)

@Ann(a = [
    1,
], b = 2)
val p = 1

val q = foo(1, a
    .b)

val r = foo(
    1)

val s = foo(1,
)

val t = if (foo(1,
        2)) 1 else 2

fun u() {
    x.y = foo(1,
        2)
    bar<Int,
        String>(1,
        2)
}

enum class V(val a: Int, val b: Int) {
    X(1,
        2),
}

val w = foo(*arrayOf(1,
    2), 3)
