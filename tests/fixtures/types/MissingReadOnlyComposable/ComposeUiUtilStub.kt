package androidx.compose.ui.util

// A stand-in for what the cases use of compose-ui-util, as compose-rules' tests fake it.

inline fun <T, R> List<T>.fastMap(transform: (T) -> R): List<R> = map(transform)
