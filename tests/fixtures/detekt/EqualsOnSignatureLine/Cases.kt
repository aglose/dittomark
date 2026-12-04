package cases

fun foo()
    = 1

fun foo2() = 1

fun bar() =
    2

fun one(): Int
    = 1

fun two(
    foo: String
)
    = 2

fun three(
    foo: String
): Int
    = 3

fun one2(): Int =
    1

fun two2()
    : Int =
    2

fun three2():
    Int =
    3

fun four(
    foo: String
): Int =
    4

fun five(
    foo: String
)
: Int =
    5

fun six(
    foo: String
)
:
Int =
    6

fun <V> oneW(): Int where V : Number
    = 1

fun <V> twoW(
    foo: String
) where V : Number
    = 2

fun <V> threeW(
    foo: String
): Int
    where V : Number
    = 3

fun <V> oneW2(): Int where V : Number =
    1

fun <V> twoW2() : Int
    where V : Number =
    2

fun block() {
}

fun block2()
{
}

fun block3()
:
Unit
{
}

// Comments between the signature and the equals sign.
fun lineComment() // trailing
    = 1

fun blockCommentSameLine() /* a comment */ = 1

fun blockCommentMultiLine() /* a
    comment */ = 1

fun blockCommentThenBreak() /* a comment */
    = 1

fun breakThenBlockComment()
    /* a comment */ = 1

// A default value's equals sign is not the function's.
fun defaults(a: Int
    = 1, b: Int = 2) = a + b

fun defaults2(a: Int
    = 1, b: Int = 2)
    = a + b

class Members {
    fun member()
        = 1

    fun member2() = 1

    val property: Int
        get()
            = 1

    val property2: Int
        = 1

    fun String.extension(): Int
        = length

    @Suppress("EqualsOnSignatureLine")
    fun suppressed()
        = 1
}

val anonymous = fun()
    = 1

val anonymous2 = fun(): Int = 1

fun local() {
    fun inner()
        = 1
    val x = fun(a: Int): Int
        = a
}

fun
    weird()
    =
    1

// Functions inside a function are not visited.
fun outer(a: () -> Int = fun()
    = 1) {
    class Local {
        fun member()
            = 1
    }
    val o = object {
        fun member()
            = 1
    }
    listOf(1).map(fun(x: Int)
        = x)
}

val topLevelObject = object {
    fun member()
        = 1
}

val topLevelLambda = {
    fun inLambda()
        = 1
}

class Outer(val a: () -> Int = fun()
    = 1) {
    init {
        fun inInit()
            = 1
    }

    val p: Int
        get() {
            fun inGetter()
                = 1
            return inGetter()
        }
}
