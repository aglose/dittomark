package p

fun f(c: Boolean) {
    @Suppress("InvalidRange")
    for (i in 2..1) {}
    val x = @Suppress("InvalidRange") 2..1
    val y = @Suppress("InvalidRange") (2..1)
    @Suppress("UnconditionalJumpStatementInLoop") while (c) break
    @Suppress("potential-bugs") while (c) break
    @Suppress("detekt:potential-bugs:InvalidRange") val z = 3..1
    @SuppressWarnings("InvalidRange") val z2 = 3..1
    @Suppress("detekt.InvalidRange") val z3 = 3..1
    @Suppress("all") val z4 = 3..1
    @Suppress("ALL") val z5 = 3..1
    var i = 0
    @Suppress("UselessPostfixExpression")
    i = i++
    i = @Suppress("UselessPostfixExpression") i++
    foo(@Suppress("InvalidRange") 2..1)
    when { @Suppress("InvalidRange") 2..1 == null -> {} }
    lateinit var a: String
    @Suppress("LateinitUsage") lateinit var b: String
}

class G {
    @Suppress("ExplicitGarbageCollectionCall")
    val g = System.gc()
    val h = @Suppress("ExplicitGarbageCollectionCall") System.gc()
    val k = (@Suppress("ExplicitGarbageCollectionCall") System).gc()
}
