@file:Suppress("UNUSED_VARIABLE", "UNUSED_EXPRESSION", "UNUSED_PARAMETER")

package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.annotation.FrequentlyChangingValue

class Inv {
    @FrequentlyChangingValue operator fun invoke(): Int = 0
    @FrequentlyChangingValue operator fun invoke(x: Int): Int = x
}

class WithCompanionInvoke {
    companion object {
        @FrequentlyChangingValue operator fun invoke(): Int = 0
    }
}

class PlainCtor(val x: Int = 0)

class Holder {
    @get:FrequentlyChangingValue val inv: Inv get() = Inv()
    val plainInv: Inv = Inv()
}

@FrequentlyChangingValue fun St3?.nullableExt(): Int = 0

class St3 {
    @get:FrequentlyChangingValue val a: Int get() = 1
    fun a(): Int = 2
    @FrequentlyChangingValue fun lam(block: () -> Unit): Int = 0
    fun lam(x: Int, block: () -> Unit): Int = 0
}

@Composable
fun Locals(s: St3, n: St3?, h: Holder, i: Inv) {
    @FrequentlyChangingValue fun localAnn(): Int = 1
    localAnn()
    val o = object {
        @get:FrequentlyChangingValue val p: Int get() = 1
        @FrequentlyChangingValue fun q(): Int = 1
    }
    o.p
    o.q()
    class LocalC {
        @get:FrequentlyChangingValue val p: Int get() = 1
        @FrequentlyChangingValue fun q(): Int = 1
    }
    LocalC().p
    LocalC().q()
    i()
    i(1)
    i.invoke()
    WithCompanionInvoke()
    PlainCtor()
    PlainCtor(1)
    h.inv()
    h.plainInv()
    h.inv
    n.nullableExt()
    null.nullableExt()
    s.a
    s.a()
    s.lam { }
    s.lam(1) { }
    s.lam(block = {})
}

@Composable
fun Shadow(a: Int, s: St3) {
    with(s) {
        a
        this.a
    }
}

@Composable
fun St3.ShadowLambdaParam() {
    listOf(1).forEach { a -> a }
    listOf(1).forEach { a }
    run { val a = 5; a }
    a
}

@Composable
fun St3.ShadowLocalAfter() {
    a
    val a = 3
    a
}
