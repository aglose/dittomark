package c10

import androidx.compose.runtime.Composable

@Composable
fun Example() {
    val holder = object {
        var count = 0
    }
    println(holder.count)
}
