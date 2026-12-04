package com.adv2

import androidx.compose.runtime.*

fun remember(block: () -> Unit) = block()

@Composable
fun SameFileShadow() {
    remember { counter2 = 1 }
}

var counter2 = 0
