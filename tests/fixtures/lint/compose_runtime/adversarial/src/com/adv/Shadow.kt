package com.adv

import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.retain.retain

var counter = 0

class Shadow {
    fun remember(block: () -> Unit) = block()
    fun mutableStateOf(v: Int) = v
    fun <T> retain(block: () -> T): T = block()

    @Composable
    fun Use() {
        remember { counter = 1 }
        val a = mutableStateOf(0)
        retain { counter = 2 }
    }
}

@Composable
fun LocalShadow() {
    fun remember(block: () -> Unit) = block()
    fun mutableStateOf(v: Int) = v
    remember { counter = 3 }
    val a = mutableStateOf(0)
}

object Holder {
    fun remember(block: () -> Unit) = block()
}

@Composable
fun WithReceiver() {
    Holder.remember { counter = 5 }
}

@Composable
fun `backtick lower`() {}

@Composable
fun `Backtick upper`(): Int = 1

@Composable
fun `lowerValue`(): Int = 1

@Composable
fun `UpperUnit`() {}

@Composable
fun ÄrgerUnit() {}

@Composable
fun éclairUnit() {}

@Composable
fun ÉclairValue(): Int = 1

@Composable
fun `ꟋValue`(): Int = 1

@Composable
fun `ꟋUnit`() {}

@Composable
fun `ǅTitle`() {}

@Composable
fun `ǅTitleValue`(): Int = 1

@Composable
fun `ⒶCircled`(): Int = 1

@Composable
fun _underscore() {}

@Composable
fun `1digit`() {}
