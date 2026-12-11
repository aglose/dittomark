package c14

import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableIntState

@Composable
fun Example(state: MutableIntState) {
    state.intValue = 5
}
