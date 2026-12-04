// does not report read only usage with non read only composable operator

package androidx.compose.ui.util

inline fun <T, R> List<T>.fastMap(transform: (T) -> R): List<R> = map(transform)
