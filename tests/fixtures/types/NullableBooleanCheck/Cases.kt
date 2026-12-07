package nullablebool

fun test(b: Boolean?, nonNull: Boolean, list: List<Boolean?>) {
    // Positive in conditions
    if (b ?: false) println(1)
    if (b ?: true) println(2)
    if ((b ?: false) && nonNull) println(3)
    while (b ?: false) break
    do { break } while (b ?: true)
    when {
        b ?: false -> println(4)
        else -> println(5)
    }
    when (b ?: true) {
        true -> println(6)
        false -> println(7)
    }

    // Outside condition (only reported when onlyConditionals: false)
    val v1 = b ?: false
    val v2 = b ?: true
    val v3 = if (true) b ?: false else true
    val v4 = list.any { it ?: false }
    if (list.any { it ?: false }) println(8)

    // Negative always
    val n1 = nonNull ?: false // left is not nullable boolean (or smart cast)
    if (b != null) {
        if (b ?: false) println(9) // smart-casted to non-null Boolean!
    }
    if (b == true) println(10)
    if (b != false) println(11)
    val n2 = b ?: (false) // parenthesized right -> not BOOLEAN_CONSTANT? Let's verify!
    val n3 = b ?: nonNull
    println("$v1 $v2 $v3 $v4 $n1 $n2 $n3")
}

@Suppress("NullableBooleanCheck")
fun suppressed(b: Boolean?) {
    if (b ?: false) println(1)
}
