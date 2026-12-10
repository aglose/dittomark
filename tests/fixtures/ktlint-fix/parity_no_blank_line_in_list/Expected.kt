package test.pkg

class A :
    B,
    C

class A2 :
    B,
    C {
    val x = 1
}

fun <
    T,
    U,
> f(
    a: T,
    b: U,
): Int =
    g<
        T,
        U,
    >(
        a,
        b,
    )

fun <T> h(x: T) = x

class W<T>
    where T : Any,
          T : Comparable<T> {
    val x = 1
}

class W2<T> where T : Any {
    val x = 1
}

fun <T> w3(x: T): Int

    where T : Any = 1

fun foo(a: Int) =
    bar(
        a,
        when (a) {
            1 -> {
                2
            }

            else -> {
                3
            }
        },
        3,
    )

fun foo2(a: Int) =
    bar(
        // comment
        a,
        // c
        3, // x
    )

val v: Map<
    String,
    Int,
>? = null

class K(
    val a: Int,
)

class K2 constructor(
    val a: Int,
)
