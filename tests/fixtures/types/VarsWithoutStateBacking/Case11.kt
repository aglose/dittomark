package c11

import androidx.compose.runtime.Composable

@Composable
inline fun <T> inlineRemember(calculation: () -> T): T = calculation()

@Composable
fun Example() {
    val values = inlineRemember {
        var index = 0
        List(3) { index++ }
    }
    println(values)
}
