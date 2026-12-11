package c6

import androidx.compose.runtime.Composable
import androidx.compose.runtime.State

@Composable
fun Example(state: State<Int>): Int = state.value
