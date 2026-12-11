package androidx.compose.foundation.layout

import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier

interface LayoutScope {
    val isWide: Boolean
}

interface ColumnScope : LayoutScope

interface RowScope

interface BoxScope {
    val maxWidth: Int
    val shouldShow: Boolean
    fun shouldShow(): Boolean
}

interface PaddingValues

@Composable
fun Column(
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit,
) {
}

@Composable
fun Row(
    modifier: Modifier = Modifier,
    content: @Composable RowScope.() -> Unit,
) {
}

@Composable
fun Box(
    modifier: Modifier = Modifier,
    contentAlignment: Alignment = Alignment.Center,
    content: @Composable BoxScope.() -> Unit,
) {
}

@Composable
fun Spacer(modifier: Modifier) {
}

interface GenericScope<T> {
    val flag: Boolean
    val item: T
}

interface LazyScope : GenericScope<Int>

@Composable
fun LazyRow(
    content: @Composable LazyScope.() -> Unit,
) {
}

typealias Slot = @Composable () -> Unit

@Composable
fun TabRow(
    indicator: Slot,
    content: @Composable () -> Unit,
) {
}

@Composable
fun FlowRow(
    content: Slot,
) {
}
