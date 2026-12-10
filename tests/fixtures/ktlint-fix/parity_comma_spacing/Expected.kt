package test.pkg

fun f(
    a: Int,
    b: Int,
    c: Int,
    d: Int,
    e: Int,
) = foo(a, b, c, d, e)

val l =
    listOf(
        1,
        2,
        3, // c
        4, // c
        5,
        6 /* c */,
        7,
        8, // c
        9,
    )

enum class E {
    A,
    B /* c */,
}

enum class E2 {
    A,
    B,
}

val m = mapOf<String, Int>()
val n = arr[1, 2]
val s = "${foo(1 ,2)}"

fun <T, U> g(x: T) = x

class K(
    val a: Int, // c
    val b: Int,
)
