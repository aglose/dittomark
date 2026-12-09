package test.pkg

import android.annotation.SuppressLint
import androidx.compose.animation.core.DeferredTargetAnimation
import androidx.compose.foundation.ScrollIndicatorState
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.gestures.AnchoredDraggableState
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.grid.LazyGridState
import androidx.compose.foundation.pager.PagerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.UiMediaScope
import androidx.compose.ui.layout.LayoutBoundsHolder

@Composable
fun Reads(list: LazyListState, grid: LazyGridState, scroll: ScrollState, pager: PagerState) {
    list.firstVisibleItemIndex
    list.firstVisibleItemScrollOffset
    list.layoutInfo.totalItemsCount
    list.isScrollInProgress
    grid.firstVisibleItemIndex
    grid.layoutInfo
    scroll.value
    scroll.maxValue
    pager.currentPageOffsetFraction
    pager.currentPage
    val n: LazyListState? = list
    n?.firstVisibleItemIndex
    (list).firstVisibleItemIndex
    val x = list.firstVisibleItemIndex + 1
    println(scroll.value)
}

@Composable
fun Scopes(list: LazyListState) {
    with(list) { firstVisibleItemIndex }
    list.run { firstVisibleItemIndex }
    list.let { it.firstVisibleItemIndex }
    listOf(1).forEach { list.firstVisibleItemIndex }
    listOf(1).map { list.firstVisibleItemIndex }.size
    val d = remember { derivedStateOf { list.firstVisibleItemIndex > 0 } }
    val r = remember { list.firstVisibleItemIndex }
    LaunchedEffect(list) { snapshotFlow { list.firstVisibleItemIndex } }
    val f = { list.firstVisibleItemIndex }
    val g = @Composable { list.firstVisibleItemIndex }
    val h: @Composable () -> Int = { list.firstVisibleItemIndex }
    Thread { list.firstVisibleItemIndex }
    val ref = list::firstVisibleItemIndex
    val o = object { val y = list.firstVisibleItemIndex; fun z() = list.firstVisibleItemIndex }
    fun local() = list.firstVisibleItemIndex
    @Composable fun local2() = list.firstVisibleItemIndex
    val anon = fun() = list.firstVisibleItemIndex
}

fun notComposable(list: LazyListState) = list.firstVisibleItemIndex

val LazyListState.ext: Int
    @Composable get() = firstVisibleItemIndex

val LazyListState.ext2: Int
    get() = firstVisibleItemIndex

@Composable
fun LazyListState.Extension() {
    firstVisibleItemIndex
    this.firstVisibleItemScrollOffset
}

class Holder(val state: LazyListState) {
    @Composable
    fun Content() {
        state.firstVisibleItemIndex
        this.state.firstVisibleItemIndex
    }

    val plain = state.firstVisibleItemIndex
}

class MyIndicator : ScrollIndicatorState {
    override val scrollOffset: Int get() = 0
    override val contentSize: Int get() = 0
    override val viewportSize: Int get() = 0
}

@Composable
fun Overrides(mine: MyIndicator, base: ScrollIndicatorState) {
    mine.scrollOffset
    base.scrollOffset
    base.contentSize
}

@Composable
fun Generic(a: AnchoredDraggableState<String>, d: DeferredTargetAnimation<Float, *>) {
    a.offset
    a.progress
    a.currentValue
    d.pendingTarget
}

@Composable
fun Media(m: UiMediaScope, h: LayoutBoundsHolder) {
    m.windowWidth
    m.windowHeight
    m.windowPosture
    m.hasMicrophone
    h.bounds
}

@Suppress("FrequentlyChangingValue")
@Composable
fun Suppressed1(list: LazyListState) {
    list.firstVisibleItemIndex
}

@Suppress("FrequentlyChangedStateReadInComposition")
@Composable
fun Suppressed2(list: LazyListState) {
    list.firstVisibleItemIndex
}

@SuppressLint("FrequentlyChangedStateReadInComposition")
@Composable
fun Suppressed3(list: LazyListState) {
    list.firstVisibleItemIndex
}

@Composable
fun Suppressed4(list: LazyListState) {
    //noinspection FrequentlyChangedStateReadInComposition
    list.firstVisibleItemIndex
    //noinspection FrequentlyChangingValue
    list.firstVisibleItemScrollOffset
}
