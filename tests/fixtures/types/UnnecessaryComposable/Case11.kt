package c11

import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue

class Holder(state: MutableState<Int>) {
    var count by state

    @Composable
    fun Example() {
        this.count = 5
    }
}
