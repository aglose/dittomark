package com.adv3

import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember

var counter3 = 0

fun remember(block: () -> Unit) = block()

@Composable
fun ExplicitVsSameFile() {
    remember { counter3 = 1 }
}

@Composable
fun ParamShadow(mutableStateOf: (Int) -> Any) {
    val a = mutableStateOf(1)
}

@Composable
fun LocalValShadow() {
    val mutableStateOf = { x: Int -> x }
    val a = mutableStateOf(1)
}

@Composable
fun LocalAfter() {
    remember { counter3 = 2 }
    fun remember(block: () -> Unit) = block()
}

class ExtMember {
    fun String.mutableStateOf(v: Int) = v
    @Composable
    fun Use() {
        val b = "x".mutableStateOf(2)
    }
}
