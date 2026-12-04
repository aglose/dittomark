package other

import androidx.compose.runtime.Composable
import androidx.compose.runtime.saveable.autoSaver

fun <T> rememberSaveable(vararg inputs: Any?, init: () -> T): T = init()

@Composable
fun NotSaveable() {
    val a = rememberSaveable(autoSaver<Int>()) { 1 }
}
