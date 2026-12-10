package test.pkg

enum class E1 {
    A,
    B,
}

enum class E2 {
    A,
    B,
    ;

    fun f() = 1
}

enum class E3(
    val x: Int,
) {
    A(1),
    B(2), // comment
}

enum class E4 {
    A,
    B,
}

enum class E5 {
    A,
    B, // c
}

enum class E6 {
    A,
    B /* c */,
    ;

    fun f() = 1
}

enum class E7 {
    A,
    B {
        override fun toString() = "b"
    }, ;

    fun f() = 1
}

enum class E8 { A, B, }

enum class E9 {
    A,
    B,
}

enum class E10 {
    A,
    B,
    ;

    fun f() = 1
}

class G<
    A,
    B,
>

fun <
    A,
    B,
> g() = 1

class H<A, B>

fun des(p: Pair<Int, Int>) {
    val (
        a,
        b,
    ) = p
    val (c, d) = p
    val l =
        listOf(p).map {
            (
                x,
                y,
            ),
            ->
            x + y
        }
    for ((
        i,
        j,
    ) in listOf(p)) {
        println(i + j)
    }
}

fun lam() {
    val f = {
        a: Int,
        b: Int,
        ->
        a + b
    }
    val g = {
        a: Int,
        b: Int,
        ->
        a + b
    }
    val h = { a: Int, b: Int -> a + b }
    val k = {
        a: Int,
        b: Int,
        ->
        a + b
    }
    listOf(1).forEachIndexed {
        index,
        value,
        ->
        println(index + value)
    }
    listOf(1).forEachIndexed {
        index, // c
        value,
        ->
        println(index + value)
    }
}

fun wh(x: Int) =
    when (x) {
        1,
        2,
        -> "a"

        3,
        4,
        -> "b"

        5, 6 -> "c"

        7,
        8,
        -> "d"

        9,
        10, // c
        -> "f"

        11,
        12, // c
        -> "g"

        else -> "e"
    }

fun fn(
    a: Int,
    b: Int,
) = a + b

fun fn2(
    a: Int,
    b: Int, // c
) = a + b

fun fn3(
    a: Int,
    b: Int,
) = a + b

class K(
    val a: Int,
    val b: Int, // c
)
