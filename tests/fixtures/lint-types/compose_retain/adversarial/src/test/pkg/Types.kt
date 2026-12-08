package test.pkg

import android.content.Context
import android.view.View
import androidx.compose.runtime.Composable
import androidx.compose.runtime.annotation.DoNotRetain
import androidx.compose.runtime.retain.retain
import androidx.fragment.app.DialogFragment

class Views<T> : ArrayList<T>()

class OutBox<out T>(val t: T) : AbstractList<T>() {
    override val size: Int get() = 1
    override fun get(index: Int): T = t
}

class InBox<in T> : Comparable<T> {
    override fun compareTo(other: T): Int = 0
}

class Holder<T>(val t: T)

@DoNotRetain("root")
interface MarkedRoot

interface MidIface : MarkedRoot

class Leaf : MidIface

open class MarkedBase @DoNotRetain("ignored on a constructor") constructor()

@DoNotRetain(explanation = "named")
open class NamedMarked

class FromNamed : NamedMarked()

class GrandChild : FromNamed()

@DoNotRetain("")
class EmptyWhy

@DoNotRetain
class NoWhy

const val WHY = "constant"

@DoNotRetain(WHY)
class ConstWhy

@DoNotRetain("tab\there")
class EscapedWhy

@DoNotRetain("""raw""")
class RawWhy

typealias DNR = DoNotRetain

@DNR("via alias")
class AliasMarked

fun consume(a: Any) {}

@Composable
fun Types(view: View, ctx: Context, mid: MidIface, flag: Boolean, nullable: View?, frag: DialogFragment) {
    retain { Views<View>() }
    retain { OutBox(view) }
    retain { InBox<View>() }
    retain { Holder(view) }
    retain { Leaf() }
    retain { mid }
    retain(mid) { 1 }
    retain { FromNamed() }
    retain { GrandChild() }
    retain { EmptyWhy() }
    retain { NoWhy() }
    retain { ConstWhy() }
    retain { EscapedWhy() }
    retain { RawWhy() }
    retain { AliasMarked() }
    retain { MarkedBase() }
    retain { frag }
    retain { ArrayList<View>() }
    retain { HashMap<String, View>() }
    retain { mutableListOf<View>() }
    retain { listOf(listOf(view)) }
    retain { mapOf(Pair("a", view)) }
    retain { listOf<View?>(null) }
    retain { arrayOf(view) }
    retain { listOf(arrayOf(view)) }
    retain { setOf(ctx).asIterable() }
    retain { sequenceOf(view) }
    retain { lazy { view } }
    retain { view.touchables }
    retain { view.rootView }
    retain { view.parent }
    retain { runCatching { view } }
    retain { view to 1 }
    retain { listOf(Leaf()) }
    retain { setOf(mid) }
    retain { view }.context
    val a: Any = retain { view }
    val b: View? = retain { view }
    consume(retain { view })
    val c = if (flag) retain { view } else ctx
    val d = nullable ?: retain { view }
    val e = { retain { view } }
    val g: () -> Any = { retain { view } }
    val s = "${retain { view }}"
    for (i in 0..1) retain { view }
    val h = fun(): View = retain { view }
    val k = fun() { retain { view } }
    retain(calculation = { view })
    retain(*arrayOf<Any>(ctx)) { 1 }
    retain(*arrayOf<Any>(ctx), view) { 1 }
    retain(nullable) { 1 }
    retain(listOf(view)) { 1 }
    retain(ctx, ctx) { ctx }
    retain<Any> { view }
    retain<View?> { null }
    retain { nullable }
    consume(listOf(a, b, c, d, e, g, s, h, k))
}

@Composable
fun <T : View> Generic(t: T, list: List<T>) {
    retain { t }
    retain(t) { 1 }
    retain { list }
}

@Composable
fun Anonymous(ctx: Context) {
    retain { object : View(ctx) {} }
    retain {
        class LocalView(c: Context) : View(c)
        LocalView(ctx)
    }
}
