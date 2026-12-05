@file:Suppress("unused")

package fixture

annotation class A

annotation class B(val v: Int = 0)

@A

fun blankAfter() {}

@A
// comment
fun commentAfter() {}

@A // same line
fun sameLineComment() {}

@A /* block */
fun sameLineBlock() {}

@A
/* own line */
fun ownLineBlock() {}

@A
/** doc */
fun kdocAfter() {}

@A

// comment after blank
fun blankThenComment() {}

@A @B

fun twoBlank() {}

@A

@B
fun betweenAnnotations() {}

@A public

fun keywordThenBlank() {}

@A

public fun blankThenKeyword() {}

@A
@B(1)
fun fine() {}

class C(
    @A

    val p: Int,
    @A
    // comment
    val q: Int,
) {
    @A

    val x = 1

    @A
    get

    fun f(@A

    v: Int) {}
}

@[A B]

fun grouped() {}

fun local() {
    @A

    val y = 1
    @A

    println(y)
}
