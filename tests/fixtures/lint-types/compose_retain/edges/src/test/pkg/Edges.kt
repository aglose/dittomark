package test.pkg

import android.content.Context
import android.view.View
import androidx.compose.runtime.Composable
import androidx.compose.runtime.RememberObserver
import androidx.compose.runtime.annotation.DoNotRetain
import androidx.compose.runtime.retain.RetainObserver
import androidx.compose.runtime.retain.retain

class Obs : RememberObserver {
    override fun onRemembered() {}
    override fun onForgotten() {}
    override fun onAbandoned() {}
}

@DoNotRetain("marked")
class Marked

@JvmInline
value class WrapView(val v: View)

@JvmInline
@DoNotRetain("value")
value class MarkedValue(val i: Int)

typealias Ctx = Context
typealias ViewList = List<View>
typealias ObsAlias = Obs

open class ContextObs(c: Context) : View(c), RememberObserver {
    override fun onRemembered() {}
    override fun onForgotten() {}
    override fun onAbandoned() {}
}

@DoNotRetain("both")
class Everything(c: Context) : ContextObs(c)

interface Source {
    val context: Context
    fun observer(): Obs
}

val Source.view: View get() = View(context)

fun <T> generic(t: T): T = t
inline fun <reified T> make(): T = TODO()

class Retainer {
    @Composable
    fun Member(c: Context) {
        retain { c }
    }

    @get:Composable
    val prop: Obs
        get() = retain { Obs() }
}

@Composable
fun Edges(context: Context, view: View, any: Any, source: Source, nullable: Context?, flag: Boolean, i: Int) {
    retain { WrapView(view) }
    retain { MarkedValue(1) }
    retain<Ctx> { context }
    retain<ViewList> { listOf(view) }
    retain { ObsAlias() }
    retain { ContextObs(context) }
    retain { Everything(context) }
    retain { source.context }
    retain { source.observer() }
    retain { source.view }
    retain { generic(context) }
    retain { make<Context>() }
    retain { nullable!! }
    retain { nullable ?: context }
    retain { any as Context }
    retain { any as? View }
    retain { when (i) { 1 -> context; else -> context } }
    retain { if (any is Context) any else context }
    retain { context.let { it } }
    retain { with(source) { context } }
    retain { retain { context } }
    retain { TODO() }
    retain<Nothing?> { null }
    retain<Context?> { null }
    retain<List<Context>?> { null }
    retain { Obs().also { } }
    retain { return@retain context }
    retain(i) { context }
    retain(context, view, any) { Obs() }
    retain(nullable ?: view) { 1 }
    if (any is View) {
        retain(any) { 1 }
        retain { any }
    }
    run {
        retain { view }
    }
    listOf(1).forEach { _ ->
        retain { view }
    }
    fun local(): View = retain { view }
    val lambda: @Composable () -> Unit = { retain { Marked() } }
}

fun notComposable(context: Context) {
    retain { context }
}

@Composable
fun Shadowed(context: Context) {
    fun retain(calculation: () -> Context): Context = calculation()
    retain { context }
}

@Composable
fun OtherRetain(context: Context) {
    other.retain { context }
}
