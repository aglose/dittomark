package case01

annotation class CustomForbidden
annotation class NoReasonAnn
annotation class StringOnlyAnn
annotation class AllowedAnn

typealias AliasCustom = CustomForbidden

@SuppressWarnings("unused")
class A {
    @java.lang.Deprecated
    fun old() {}

    @field:SuppressWarnings("unused")
    val x: Int = 1

    @CustomForbidden
    fun f1() {}

    @NoReasonAnn
    fun f2() {}

    @StringOnlyAnn
    fun f3() {}

    @AliasCustom
    fun f5() {}

    @AllowedAnn
    fun ok1() {}

    @kotlin.Deprecated("ok")
    fun ok2() {}

    @Suppress("ForbiddenAnnotation")
    @SuppressWarnings("unused")
    fun suppressed() {}
}

fun makeAnn(): CustomForbidden = CustomForbidden()

fun useExpr(a: CustomForbidden): CustomForbidden {
    val x = makeAnn()
    val y = case01.CustomForbidden()
    val z = (a)
    println(x)
    println(y)
    println(z)
    return a
}
