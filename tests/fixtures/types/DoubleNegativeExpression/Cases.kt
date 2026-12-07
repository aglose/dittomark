package doubleneg

class CustomBool {
    fun not(): Boolean = false
}

class Box(val flag: Boolean)

fun test(b: Boolean, nb: Boolean?, box: Box, custom: CustomBool) {
    // Positive cases
    val p1 = !!b
    val p2 = !b.not()
    val p3 = b.not().not()
    val p4 = !!!b
    val p5 = !b.not().not()
    val p6 = b.not().not().not()
    val p7 = !box.flag.not()
    val p8 = box.flag.not().not()
    val p9 = nb?.not()?.not()
    val p10 = (nb?.not())?.not() // parenthesized breaks chain!

    // Negative cases
    val n1 = !b
    val n2 = b.not()
    val n3 = !(b.not())
    val n4 = (!b).not()
    val n5 = !custom.not()
    val n6 = custom.not().not()
    val n7 = b.not().toString()
    val n8 = (!b).toString()

    println("$p1 $p2 $p3 $p4 $p5 $p6 $p7 $p8 $p9 $p10")
    println("$n1 $n2 $n3 $n4 $n5 $n6 $n7 $n8")
}

@Suppress("DoubleNegativeExpression")
fun suppressed(b: Boolean) = !!b
