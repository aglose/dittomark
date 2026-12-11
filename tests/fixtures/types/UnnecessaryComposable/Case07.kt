package c7

import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue

@Composable
fun Example(state: State<Int>): Int {
    val count by state
    return count
}
