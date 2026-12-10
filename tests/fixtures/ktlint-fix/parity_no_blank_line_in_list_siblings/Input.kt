package test.pkg

fun f1(a: Int)

{
}

fun f2(a: Int)

= 1

fun f3(a: Int)

: Int = 1

class C1(val a: Int)

{
    val x = 1
}

class C2(val a: Int)

    : B()

class C3<T>

    : B()

class C4<T> : B

    where T : Any

val x = foo(1)

    .bar()

fun <T> f4()

    where T : Any {
}

interface I : B

    // comment
{
}

interface I2 : B // comment

{
}

val p = foo<Int>

    .bar

fun <T> f5(): List<T>

{
    return emptyList()
}

class C6 : B

// comment

class C7<T> : B where T : Any

// comment

class C8<T> : B where T : Any /* c */

{
    val x = 1
}

class C9 : B, C

class C10
