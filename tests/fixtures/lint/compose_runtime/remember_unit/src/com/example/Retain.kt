package com.example

import androidx.compose.runtime.Composable
import androidx.compose.runtime.retain.retain

@Composable
fun Retains(box: Box, flag: Boolean) {
    retain { counter = 1 }
    retain(box) { box.value = 2 }
    retain(box, 1) { box.value = 2 }
    retain { }
    retain<Unit> { 42 }
    retain { counter }
    retain { for (i in 0..1) counter = i }
    retain { val x = 1 }
    retain { Unit }
    retain(calculation = { counter = 7 })
    androidx.compose.runtime.retain.retain { counter = 11 }
    retain { counter += 1 }
    retain { if (flag) counter = 1 }
    retain { if (flag) counter = 1 else counter = 2 }
    retain { when { flag -> counter = 1 } }
    retain { return@retain }
    retain { fun local() {} }
    retain { kotlin.Unit }
    retain { while (false) {} }
    retain { if (flag) 1 }
    retain label@{ counter = 13 }
    retain @Suppress("x") { }
    retain label@{ for (i in 0..1) {} }
    retain { if (flag) { val x = 1 } else { } }
    val any: Any = retain { counter = 3 }
    retain { box.list[0] = 1 }
}
