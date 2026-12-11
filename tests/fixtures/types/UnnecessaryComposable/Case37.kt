package c37

import androidx.compose.runtime.Composable
import androidx.compose.runtime.State

inline fun later(crossinline block: () -> Int): () -> Int = { block() }

@Composable
fun Example(state: State<Int>): () -> Int = later {
    state.value
}
