package com.gaps2

import androidx.compose.runtime.*

fun mutableStateOf(v: Int) = v

@Composable
fun OtherFileShadow() {
    remember { counter2 = 2 }
    val x = mutableStateOf(1)
}
