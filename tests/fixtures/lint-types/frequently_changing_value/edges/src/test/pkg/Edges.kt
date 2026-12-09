@file:Suppress("UNUSED_VARIABLE", "UNUSED_EXPRESSION")

package test.pkg

import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.SearchBarState
import androidx.compose.material3.TooltipScope
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.annotation.FrequentlyChangingValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.unit.IntOffset

@Composable
fun Wrapper(content: @Composable () -> Unit) = content()

fun Plain(block: () -> Unit) = block()

inline fun InlinePlain(block: () -> Unit) = block()

inline fun Crossed(crossinline block: () -> Unit) = Runnable { block() }

@Composable
inline fun InlineComposable(block: () -> Unit) = block()

class Ctor(@get:FrequentlyChangingValue val x: Int, val y: Int)

@Composable
fun Lambdas(list: LazyListState, scroll: ScrollState) {
    Wrapper { list.firstVisibleItemIndex }
    Plain { list.firstVisibleItemIndex }
    InlinePlain { list.firstVisibleItemIndex }
    Crossed { list.firstVisibleItemIndex }
    InlineComposable { list.firstVisibleItemIndex }
    Wrapper { Plain { list.firstVisibleItemIndex } }
    Plain { Wrapper { list.firstVisibleItemIndex } }
    LazyColumn(state = list) {
        list.firstVisibleItemIndex
        item { list.firstVisibleItemIndex }
    }
    Box(Modifier.drawBehind { scroll.value })
    Box(Modifier.offset { IntOffset(0, scroll.value) })
    val idx by remember { derivedStateOf { list.firstVisibleItemIndex } }
    idx
}

@Composable
fun Expressions(list: LazyListState?, scroll: ScrollState, c: Ctor) {
    "${list?.firstVisibleItemIndex}"
    "${scroll.value}"
    if (scroll.value > 0) Unit
    when (scroll.value) { 0 -> Unit else -> Unit }
    val a = list?.firstVisibleItemIndex ?: 0
    val b = list!!.firstVisibleItemIndex
    val s: Any = scroll
    if (s is ScrollState) s.value
    (s as ScrollState).value
    c.x
    c.y
    val local = scroll
    local.value
    scroll.value.toString()
    scroll.value.let { it + 1 }
}

@Composable
fun Defaults(scroll: ScrollState, v: Int = scroll.value) {
}

class Prop(val scroll: ScrollState) {
    val composed: Int
        @Composable get() = scroll.value
    val plain: Int
        get() = scroll.value
    @Composable
    fun Body() = scroll.value
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun Material(t: TooltipScope, s: SearchBarState) {
    t.obtainAnchorBounds()
    s.progress
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun TooltipScope.MaterialImplicit() {
    obtainAnchorBounds()
}

@Suppress("FrequentlyChangingValue")
class SuppressedClass(val scroll: ScrollState) {
    @Composable
    fun Body() = scroll.value
}

@Composable
fun Elvis(list: LazyListState?, scroll: ScrollState) {
    val a = null ?: scroll.value
    val b = (list?.firstVisibleItemIndex) ?: scroll.value
    val c = list?.let { it.firstVisibleItemIndex } ?: 0
    val d = list?.run { Wrapper { firstVisibleItemIndex } } ?: 0
    (list?.firstVisibleItemIndex ?: 0) + scroll.value
    list?.firstVisibleItemIndex ?: return
}
