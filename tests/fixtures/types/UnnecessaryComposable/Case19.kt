package c19

import androidx.compose.runtime.Composable

@Composable
fun (@Composable () -> Unit).Wrapper() {
    println(this)
}
