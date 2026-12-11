package c27

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf

val LocalCount = compositionLocalOf { 0 }

@Composable
fun PartitionExample(items: List<Int>): Pair<List<Int>, List<Int>> = items.partition { item ->
    item > LocalCount.current
}

@Composable
fun MapIndexedNotNullExample(items: List<Int>): List<Int> = items.mapIndexedNotNull { index, item ->
    index + item + LocalCount.current
}

@Composable
fun ZipExample(items: List<Int>, other: List<Int>): List<Int> = items.zip(other) { left, right ->
    left + right + LocalCount.current
}

@Composable
fun ChunkedExample(items: List<Int>): List<Int> = items.chunked(2) { chunk ->
    chunk.sum() + LocalCount.current
}

@Composable
fun WindowedExample(items: List<Int>): List<Int> = items.windowed(2) { window ->
    window.sum() + LocalCount.current
}
