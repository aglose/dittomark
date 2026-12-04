package com.example

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember as rem
import androidx.compose.runtime.retain.retain as ret

@Composable
fun Aliases() {
    rem { counter = 1 }
    ret { counter = 2 }
}
