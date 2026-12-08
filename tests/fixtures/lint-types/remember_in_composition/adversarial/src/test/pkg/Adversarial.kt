package test.pkg

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.ui.focus.*
import test.pkg.other.FocusRequester as OtherFR
import test.pkg.other.Made
import test.pkg.other.Made as Made2
import test.pkg.other.Source
import test.pkg.other.otherMake
import test.pkg.other.otherExt
import test.pkg.other.otherMake as om

@Composable
fun Aliases() {
    FR()
    OtherFR()
    Made()
    Made2()
    om()
    otherMake()
    "a".otherExt()
    viaAlias()
}

@Composable
fun ShadowLocalFun() {
    fun FocusRequester(): Int = 3
    FocusRequester()
    fun make(): Int = 2
    make()
}

@Composable
fun ShadowLocalClass() {
    class FocusRequester
    FocusRequester()
}

@Composable
fun Generics(n: Int?) {
    Gen(1)
    Gen<String>("a")
    Gen(n)
    n.nullableExt()
    "x".nullableExt()
}

@Composable
fun Overloads(member: Member) {
    over("s")
    over(1)
    num(1)
    num(1L)
    member.f()
    with(member) { f() }
    Overloaded(1)
    Overloaded("s")
}

@Composable
fun Chains(c: C, s: S, b: B, a: A, n: N, k: K, q: Q, m: M, p: P, src: Source) {
    c.f()
    c.g(1)
    c.g("s")
    b.f()
    a.g(2)
    s.build("x")
    n.v
    k.v
    q.v
    m.v
    p.v
    src.v
    k?.v
    (k).v
    (k.v)
}

@Composable
fun Smart(counter: Counter, sub: SubCounter, anyC: Any, ann: Annotated) {
    sub.count
    counter.plain
    if (anyC is Counter) anyC.count
    (anyC as Counter).count
    ann.count
    topProp
    val t: Token = Token()
}

@Composable
fun <T : Counter> Bounded(t: T) {
    t.count
}

@Composable
fun Lambdas() {
    Cross { make() }
    NoInl { make() }
    Inl { make() }
    Inl { Inl { make() } }
    val anon = fun() { make() }
    run label@{ make() }
    listOf(1 to 2).forEach { (a, b) -> make() }
    Column { make() }
    Row { Column { make() } }
    LazyColumn { make() }
    LazyColumn { item { make() } }
    CompositionLocalProvider { make() }
    remember(key1 = 1) { make() }
    Singleton()
}

@Composable
fun Exprs(flag: Boolean, x: Int?) {
    val a = if (flag) make() else null
    val b = x ?: make()
    val c = (make())
    val d = make()!!
    val e = listOf(1).map { make() }.firstOrNull() ?: 0
    when { topProp > 0 -> make() }
    val f = try { make() } catch (e: Exception) { 0 }
    val g = arrayOf(make())
    val h = "${make()}"
}

@Composable
@Suppress("UnrememberedAnimatable")
fun WrongSuppress() {
    FocusRequester()
}

@Composable
fun StatementSuppress() {
    @Suppress("RememberInComposition")
    val a = make()
    @Suppress("UnrememberedMutableInteractionSource")
    val b = make()
    make()
}
