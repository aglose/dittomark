package c12

import androidx.compose.runtime.Composable

@Composable
inline fun <T> inlineRemember(calculation: () -> T): T = calculation()

@Composable
fun Example() {
    val content = inlineRemember {
        @Composable {
            var count = 0
            println(count)
        }
    }
    content()
}
