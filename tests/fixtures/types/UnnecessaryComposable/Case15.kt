package c15

import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableIntState

@Composable
fun Example(state: MutableIntState) {
    state.intValue += 1
}
