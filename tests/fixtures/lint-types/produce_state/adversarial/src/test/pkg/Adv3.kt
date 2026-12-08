package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.ProduceStateScope as PSS
import androidx.compose.runtime.produceState

fun viaAlias(s: PSS<Int>) {}
fun fakeScope(s: test.fake.ProduceStateScope) {}
fun fakeMutable(s: test.fake.MutableState) {}
typealias PS3 = PSS<Int>
fun <T : PS3> viaAliasBound(t: T) {}
fun nullableAlias(s: MSA?) {}

object Inv2 {
    operator fun invoke(s: PSS<Int>) {}
}

class WithInvoke {
    companion object {
        operator fun invoke(s: MutableState<Int>): WithInvoke = WithInvoke()
    }
}

class Ctor2(val x: Int) {
    constructor(s: PSS<Int>) : this(0)
}

class Init {
    init {
        produceState(0) { }
    }
    val prop = produceState(0) { }
}

@Composable
fun More3(ms: MutableState<Int>?) {
    val a = produceState(0) { viaAlias(this) }
    val b = produceState(0) { fakeScope(test.fake.ProduceStateScope()) }
    val c = produceState(0) { fakeMutable(test.fake.MutableState()) }
    val d = produceState(0) { viaAliasBound(this) }
    val e = produceState(0) { nullableAlias(null) }
    val f = produceState(0) { Inv2(this) }
    val g = produceState(0) { WithInvoke(ms!!) }
    val h = produceState(0) { Ctor2(this) }
    val i = produceState(0) { Ctor2(1) }
    val j = produceState(0, { })
    val k = produceState(0, { value = 1 })
    val l = produceState(0) { ms?.let { viaAlias(this) } }
    val m = produceState(0) { fun loc(s: Int = 0.also { viaAlias(this) }) {} }
    val n = produceState(0) { listOf(1).forEach { if (it > 0) return@forEach } }
    val o = produceState(0) { try { } catch (e: Exception) { } finally { } }
    val p = produceState(0) { for (value in 0..2) { } }
    val q = produceState(0) { while (true) { break } }
}
