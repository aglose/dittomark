package com.adv2

import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf as msf
import androidx.compose.runtime.remember

fun mutableStateOf(v: Long) = v

@Composable
fun ExplicitBeatsPackage() {
    remember { counter2 = 3 }
    val a = msf(1)
}

@Composable
fun RememberLater() {
    remember { counter2 = 4 }
}

class Later {
    @Composable
    fun Inner() {
        remember { counter2 = 5 }
    }

    inner class Nested {
        @Composable
        fun Deeper() {
            remember { counter2 = 6 }
        }
    }

    companion object {
        fun remember(block: () -> Unit) = block()
    }
}

class Unrelated {
    fun remember(block: () -> Unit) = block()
}
