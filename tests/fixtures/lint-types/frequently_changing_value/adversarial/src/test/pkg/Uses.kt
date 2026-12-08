@file:Suppress("UNUSED_VARIABLE", "UNUSED_EXPRESSION")

package test.pkg

import android.annotation.SuppressLint
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import test.other.topFun
import test.other.top
import test.other.*
import test.other.Fake

@Composable
fun Imports() {
    // Explicit imports from test.other beat the same package's declarations.
    top
    topFun()
    // Star import loses to the same package.
    top2
    topFun2()
    test.pkg.top
    test.pkg.topFun()
    test.other.top
}

@Composable
fun Shadowing(s: St, top: Int) {
    top
    val a = 1
    a
    fun c(): Int = 0
    c()
    with(s) {
        a
        c()
        this.a
        this.c()
    }
}

@Composable
fun St.Receivers(other: St) {
    a
    with(other) {
        a
        this@Receivers.a
    }
}

@Composable
fun Generics(b: Box<Int>, b2: Box<String>?, al: Alias) {
    b.value
    b.get()
    b2?.value
    b2?.get()
    al.a
    al.c()
}

@Composable
fun <T : St> Bounded(t: T, l: List<St>) {
    t.a
    t.c()
    l[0].a
    l.first().c()
    l.map { it.a }
    l.forEach { it.a }
}

@Composable
fun Desugared(s: St, n: St?) {
    val (x, y) = s
    val (p, q) = s.pair
    for (i in s) {}
    for (i in s.arr) {}
    val d by s
    1 in s
    -s
    s < s
    s inf s
    s.inf(s)
    s.lam()
    s.lam.invoke()
    s.arr[0] = 1
    s.arr[0]
    s.v = s.v
    s.v += s.a
    when (val w = s.a) { else -> Unit }
    n?.n ?: 0
    s.n ?: s.a
    run { s.a } ?: 0
    s.ov(1)
    s.ov("")
    s.n!!
    s.n?.plus(1)
}

@Composable
fun Lambdas(s: St) {
    run(fun() { s.a })
    val f = fun() { s.a }
    val g = @Composable fun() { s.a }
    remember { s.a }
    remember(s.a) { 0 }
    derivedStateOf { s.a }
    LaunchedEffect(s.a) { s.a }
    val lz by lazy { s.a }
    object : Runnable { override fun run() { s.a } }
    object { val x = s.a }
    class Local { val x = s.a }
    listOf(1).map { s.a }
    listOf(1).asSequence().map { s.a }
}

@Composable
fun Ctors(c: Ctor, bc: ByCtor, no: NoOverride, d: Delegating, gi: GenImpl) {
    c.cp
    c.untargeted
    bc.g
    no.g
    no.f()
    d.i()
    d.j
    gi.gen("")
}

@Composable
fun FakeAnn(f: Fake) {
    f.a
    f.c()
}

@Composable
fun Unresolved(s: St) {
    missing.a
    s.missing
    s.a.missing
    unknownFn(s.a)
}

@SuppressLint("FrequentlyChangingValue")
@Composable
fun SuppressedLint(s: St) {
    s.a
}

@Composable
fun SuppressedLocal(s: St) {
    @Suppress("FrequentlyChangingValue")
    val x = s.a
    //noinspection FrequentlyChangedStateReadInComposition
    s.c()
    s.a
}

@Composable
fun References(s: St) {
    s.a::toString
    s::a
    St::c
    (s.a).toString()
    s.apply { a }
    s.let { it.a }
    s.also { it.c() }
}
