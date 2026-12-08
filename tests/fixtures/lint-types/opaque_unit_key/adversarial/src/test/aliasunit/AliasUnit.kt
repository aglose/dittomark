package test.aliasunit

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import kotlin.Unit as Nada

// Importing `kotlin.Unit` under another name hides the default import's `Unit`.
fun act(): Nada {}
val declared: Unit = Nada
fun unresolvedUnit(): Unit {}

@Composable
fun AliasUnit() {
    remember(Nada) { 1 }
    remember((Nada)) { 1 }
    remember(act()) { 1 }
    remember(declared) { 1 }
    remember(unresolvedUnit()) { 1 }
    remember(println()) { 1 }
}
