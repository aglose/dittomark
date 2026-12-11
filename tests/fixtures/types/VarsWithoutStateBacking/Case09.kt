package c9

import androidx.compose.runtime.Composable

@Composable
fun Example() {
    val value: Int
        get() {
            var count = 0
            return count
        }
    println(value)
}
