package c9

import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState

@Composable
fun Example(state: MutableState<Int>) {
    state.value += 1
}
