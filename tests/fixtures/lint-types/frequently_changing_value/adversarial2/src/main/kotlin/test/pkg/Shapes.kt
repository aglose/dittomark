@file:Suppress("UNUSED_VARIABLE", "UNUSED_EXPRESSION", "UNUSED_PARAMETER")

package test.pkg

import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.annotation.FrequentlyChangingValue
import androidx.compose.runtime.annotation.FrequentlyChangingValue as Fcv

@Composable
fun Wrapper(content: @Composable () -> Unit) = content()

class S2 {
    @get:FrequentlyChangingValue val a: Int get() = 1
    @get:FrequentlyChangingValue val pair: Pair<Int, Int> get() = 1 to 2
    @get:FrequentlyChangingValue var v: Int = 0
    @get:FrequentlyChangingValue val arr: IntArray get() = IntArray(1)
    @get:FrequentlyChangingValue val flag: Boolean get() = true
    @get:Fcv val aliased: Int get() = 1
    @Fcv fun aliasedFun(): Int = 1
    @get:FrequentlyChangingValue @get:JvmName("renamed") val jvm: Int get() = 1
}

val <T> List<T>.extGen: Int @FrequentlyChangingValue get() = size

@get:FrequentlyChangingValue val topA: Int get() = 1

val delegated by lazy { 1 }

@Composable
fun Destructure(s: S2, c: Boolean) {
    val (a, b) = run { s.pair }
    val (e, f) = s.pair.let { it }
    val (g, h) = if (c) s.pair else 1 to 2
    listOf(s.pair).forEach { (i, j) -> s.a }
    for ((k, l) in listOf(s.pair)) { s.a }
    val m = s.pair.first
}

@Composable
fun Elvis(s: S2, c: Boolean, n: Int?) {
    (if (c) s.a else null) ?: 0
    run { Wrapper { s.a }; null } ?: 0
    n ?: (n ?: s.a)
    (n ?: s.a) ?: 0
    listOf(s.a).firstOrNull() ?: 0
}

@Composable
fun Mutations(s: S2) {
    s.v++
    ++s.v
    s.v--
    s.arr[0]++
    s.arr[0] += 1
    s.v -= 1
    s.v = 1
    --s.v
    ++s.arr[0]
    ++(s.v)
    ++topVar
    -s.v
    !s.flag
}

@Composable
fun S2.PrefixImplicit() {
    ++v
    v++
    ++(v)
    ++this.v
    --this@PrefixImplicit.v
}

@get:FrequentlyChangingValue var topVar: Int = 0

@Composable
fun Labeled(s: S2) {
    run lbl@{ s.a }
    Wrapper(content = lbl@{ s.a })
    val cl: @Composable () -> Unit = lbl@{ s.a }
    Wrapper(@Composable lbl@{ s.a })
    Wrapper { run lbl@{ s.a } }
    lbl@ s.a
}

@Composable
fun S2.Templates() {
    "$a"
    "${a}"
    "$topA"
    "${this.a}"
}

@Composable
fun More(s: S2, l: List<Int>, scroll: ScrollState, list: LazyListState): Int {
    s.aliased
    s.aliasedFun()
    s.jvm
    l.extGen
    delegated
    val r = if (true) s.a else 0
    try { s.a } catch (e: Exception) { s.a }
    val cl: @Composable () -> Unit = { s.a }
    val nc: () -> Unit = { s.a }
    Wrapper lbl@{ s.a }
    Wrapper { fun loc() = s.a; loc() }
    object { fun x() = s.a; val y get() = s.a }
    rememberScrollState().value
    with(scroll) { value }
    scroll::value
    list.firstVisibleItemIndex.plus(scroll.value)
    topA
    val topA = 2
    topA
    return s.a
}

@Composable
fun ExprBody(s: S2) = s.a

@Composable
fun DefaultLambda(s: S2, l: () -> Int = { s.a }) {}

@Composable
fun Suppressions(s: S2) {
    @Suppress("FrequentlyChangedStateReadInComposition")
    val a = s.a
    @Suppress("frequentlychangingvalue")
    val b = s.a
    @Suppress("AndroidLintFrequentlyChangingValue")
    val c = s.a
    @Suppress("all")
    val d = s.a
    @Suppress("unused")
    val e = s.a
}
