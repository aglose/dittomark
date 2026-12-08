package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.annotation.RememberInComposition
import androidx.compose.runtime.remember

@RememberInComposition
fun make(): Int = 1

typealias ObjAlias = Obj

object Obj {
    @get:RememberInComposition
    val p: Int get() = 1
}

enum class En {
    X;

    @get:RememberInComposition
    val p: Int get() = 1
}

open class Base {
    @get:RememberInComposition
    open val v: Int get() = 1
}

class Derived : Base() {
    override val v: Int get() = super.v

    @Composable
    fun Content() {
        super.v
        v
        this.v
    }
}

class Fields {
    val c: @Composable () -> Unit = { make() }
    val d = @Composable { make() }
    val e = { make() }
}

val topC: @Composable () -> Unit = { make() }

interface Ui {
    @Composable
    fun Draw() {
        make()
    }
}

class Inv {
    @Composable
    operator fun invoke() {
        make()
    }
}

class Scope

inline fun Inl(block: () -> Unit) { block() }

@Composable
fun Scope.Ext() {
    make()
}

fun notComposable() {
    @Composable
    fun Local() {
        make()
    }
    val l = @Composable { make() }
}

@Composable
fun Returns(): Int {
    return make()
}

@Composable
fun Throws(flag: Boolean) {
    if (flag) throw IllegalStateException("${make()}")
}

@Composable
fun Expr() = make()

@Composable
fun Inlines(x: Int?, list: List<Int>) {
    val a = buildList { add(make()) }
    val b = sequence { yield(make()) }
    val c by lazy { make() }
    synchronized(this) { make() }
    Array(3) { make() }
    IntArray(3) { make() }
    Inl(fun() { make() })
    run(fun() = make())
    run({ make() })
    run(({ make() }))
    run(block = { make() })
    repeat(2) { make() }
    list.forEach { make() }
    list.map { it + make() }
    x?.let { make() }
    x ?: run { make() }
    x?.takeIf { make() > 0 }
    with(x) { make() }
    when (x) {
        make() -> Unit
        else -> Unit
    }
    try {
        make()
    } catch (e: Exception) {
        make()
    } finally {
        make()
    }
    androidx.compose.runtime.remember { make() }
    remember(make()) { 1 }
    list.forEach { fun inner() { make() } }
    list.forEach { class L { val q = make() } }
}

@Composable
fun Props(o: Obj, en: En) {
    Obj.p
    ObjAlias.p
    o.p
    En.X.p
    en.p
    with(Obj) { p }
}

class Lists {
    @get:RememberInComposition
    val items: MutableList<Int> get() = mutableListOf()

    @get:RememberInComposition
    var flag: Boolean = false
}

val Lists.shown: Int
    @Composable get() = items.size

@Composable
fun MoreProps(l: Lists, n: Lists?) {
    l.items[0] = 1
    l.items[0]
    l.items += 1
    l.items::add
    n?.items?.size
    !l.flag
    l.flag = !l.flag
    l.shown
    val (first) = l.items
    for (i in l.items) {}
    n!!.items
    l.apply { flag = true }
}
