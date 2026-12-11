package c35

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf

@Target(AnnotationTarget.EXPRESSION)
annotation class Marker

val LocalCount = compositionLocalOf { 0 }

inline fun <T> immediate(block: () -> T): T = block()

@Composable
fun LabeledExample(): Int = immediate(label@ {
    LocalCount.current
})

@Composable
fun ParenthesizedExample(): Int = immediate(({
    LocalCount.current
}))

@Composable
fun AnnotatedExample(): Int = immediate(@Marker {
    LocalCount.current
})
