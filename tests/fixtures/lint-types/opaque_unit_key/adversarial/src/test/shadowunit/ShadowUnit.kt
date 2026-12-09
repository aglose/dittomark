package test.shadowunit

import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.runtime.remember

// A class named `Unit` in the file's own package wins over the default import.
object Unit

fun notKotlinUnit(): Unit = Unit
fun realUnit(): kotlin.Unit {}
fun implicitUnit() {}

@Composable
fun ShadowUnit(c: Boolean, n: Int) {
    remember(Unit) { 1 }
    remember(notKotlinUnit()) { 1 }
    remember(realUnit()) { 1 }
    remember(implicitUnit()) { 1 }
    remember(kotlin.Unit) { 1 }
    remember(if (c) implicitUnit()) { 1 }
    remember(when (n) { 1 -> implicitUnit() }) { 1 }
    remember(listOf(1).forEach { }) { 1 }
    remember(implicitUnit().run { }) { 1 }
    key<Int>(implicitUnit()) { 1 }
    androidx.compose.runtime.remember<Int>(implicitUnit()) { 1 }
    remember(arrayOf(kotlin.Unit)) { 1 }
    remember(n.takeIf { c }?.let { implicitUnit() }) { 1 }
}
