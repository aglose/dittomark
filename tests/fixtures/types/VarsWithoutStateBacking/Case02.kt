package c2

import androidx.compose.runtime.Composable

@Composable
fun Row(content: @Composable () -> Unit) {
    content()
}

@Composable
fun Example() {
    Row {
        var count = 0
        println(count)
    }
}
