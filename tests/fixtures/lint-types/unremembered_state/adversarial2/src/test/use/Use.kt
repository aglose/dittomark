package test.use

import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import test.other.Thing
import test.pkg.*
import test.pkg.Thing as PkgThing
import test.pkg.mk as made

class MemberUser {
    fun mutableStateOf(x: Int): Int = x

    @Composable
    fun Content() {
        val a = mutableStateOf(1)
        val b = this.mutableStateOf(2)
    }
}

@Composable
fun Use(h: HasMember, foo: Foo, ds: DS) {
    val a = Thing()
    val b = PkgThing()
    val c = mk(1)
    val d = mk("")
    val e = mk(null)
    val f = made(2)
    val g = mk2(1)
    val h2 = mk2(1, 2)
    val i = with(h) { mutableStateOf(3) }
    val j = with(foo) { mutableStateOf(4) }
    val k = mutableStateOf(5)
    val Outer = Other()
    val l = Outer.Nested()
    val m = test.pkg.Outer.Nested()
    TakesBlock { mutableStateOf(6) }
    TakesBlock(ComposableBlock { mutableStateOf(7) })
    Slot(@Composable fun() { mutableStateOf(8) })
    Slot(fun() { mutableStateOf(9) })
    Slot(lbl@{ mutableStateOf(10) })
    val n = @Composable lbl@{ mutableStateOf(11) }
    val o = object {
        val p get() = mutableStateOf(12)
        val q = mutableStateOf(13)
        init {
            mutableStateOf(14)
        }
        fun r() = mutableStateOf(15)
    }
    val s = E.valueOf("A")
    val t = ds.copy(1)
    val u = object : Comparable<Int>, State<Int> {
        override val value = 0
        override fun compareTo(other: Int) = 0
    }
    val w: @Composable Int.() -> Unit = { mutableStateOf(this) }
    val x = DS(1)
}
