package c6

import androidx.compose.runtime.Composable

@Composable
fun Button(onClick: () -> Unit, content: @Composable () -> Unit) {
    content()
}

@Composable
fun Example() {
    Button(
        onClick = {
            var count = 0
            println(count)
        },
    ) {
        println("content")
    }
}
