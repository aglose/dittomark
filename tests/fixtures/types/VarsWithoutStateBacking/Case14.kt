package c14

import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue

@Composable
fun Example(state: MutableState<Int>) {
    var count by state
    count = 1
}
