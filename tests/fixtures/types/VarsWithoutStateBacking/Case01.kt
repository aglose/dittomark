package c1

import androidx.compose.runtime.Composable

@Composable
fun Example() {
    var count = 0
    if (count == 0) {
        var label = "empty"
        println(label)
    }
}
