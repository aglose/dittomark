package test.pkg

import android.content.Context
import android.view.View
import androidx.compose.runtime.Composable
import androidx.compose.runtime.RememberObserver
import androidx.compose.runtime.annotation.DoNotRetain
import androidx.compose.runtime.retain.*

@DoNotRetain("why")
class Marked

class Obs : RememberObserver {
    override fun onRemembered() {}
    override fun onForgotten() {}
    override fun onAbandoned() {}
}

enum class EnumObs : RememberObserver {
    A;
    override fun onRemembered() {}
    override fun onForgotten() {}
    override fun onAbandoned() {}
}

class MyColl<T> : AbstractList<T>() {
    override val size: Int get() = 0
    override fun get(index: Int): T = TODO()
}

class Cov<out T>(private val items: List<T>) : List<T> by items

class Inv<T>

class NotContainer<out T>

class MyView(context: Context) : View(context) {
    @Composable
    fun Content() {
        retain { this }
        retain { this@MyView }
    }
}

open class BaseObs : RememberObserver {
    override fun onRemembered() {}
    override fun onForgotten() {}
    override fun onAbandoned() {}
}
class DerivedObs : BaseObs()

@Composable
fun Infer(context: Context, view: View, views: List<View>, any: Any?, n: Int) {
    val a: Any = retain { context }
    val b: List<Any> = retain { listOf(context) }
    val c: Context? = retain { null }
    val d: BaseObs = retain { DerivedObs() }
    val e: RememberObserver = retain { DerivedObs() }
    retain<List<View>> { mutableListOf(view) }
    retain<Map<String, List<View>>> { emptyMap() }
    retain { emptyList<View>() }
    retain { listOf<View?>(null) }
    retain { buildList { add(view) } }
    retain { arrayListOf(view) }
    retain { hashSetOf(view) }
    retain { Pair(view, view).first }
    retain { views }
    retain { views.first() }
    retain { views.filter { true } }
    retain { views.map { it.context } }
    retain { context.applicationContext }
    retain { view.rootView }
    retain { context.resources }
    retain { context.getSystemService("x") }
    retain { MyColl<View>() }
    retain { Cov(views) }
    retain { NotContainer<View>() }
    retain { Inv<View>() }
    retain { listOf(Inv<View>()) }
    retain { listOf(NotContainer<View>()) }
    retain { sequenceOf(view) }
    retain { EnumObs.A }
    retain<Obs?> { null }
    retain { setOf(Marked()) }
    retain(views) { 1 }
    retain(view.context) { 1 }
    retain(any) { 1 }
    when (any) {
        is View -> retain(any) { 1 }
        is Marked -> retain(any) { 1 }
        else -> {}
    }
    val v = if (n > 0) view else null
    retain(v) { 1 }
    retain(v!!) { 1 }
    val obs = retain { Obs() }
    retain { obs }
    var mutable: Any = view
    retain(mutable) { 1 }
    mutable = context
}

@Composable
fun <T : View> Bounded(list: List<T>, t: T) {
    retain { list }
    retain { listOf(t) }
    retain(list) { 1 }
}

@Composable
fun ExpressionBody(view: View) = retain { view }

@Composable
fun ExpressionBodyTyped(view: View): View = retain { view }

@Composable
fun ReturnTyped(view: View): View {
    return retain { view }
}

@Composable
fun IfBranches(view: View, flag: Boolean) {
    if (flag) {
        retain { view }
    } else {
        retain { Marked() }
    }
    val x = if (flag) retain { view } else null
    when {
        flag -> retain { Obs() }
    }
}

@Composable
fun Lambdas(view: View, context: Context) {
    val l1 = @Composable { retain { view } }
    val l2: @Composable () -> View = { retain { view } }
    val l3: @Composable () -> Any = { retain { view } }
    listOf(1).map { retain { view } }
    listOf(1).map { if (it > 0) retain { context } else null }
    with(view) { retain { context } }
    view.apply { retain { context } }
    view.also { retain { context } }
    view.let { retain { context } }
    run { retain { Obs() } }
    run { retain { Obs() }; 1 }
}
