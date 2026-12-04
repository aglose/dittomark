package com.gaps

// Cases where lint's answer needs types lintel does not have. lintel reports nothing for the
// first group (lint does: misses), and over-reports the last group (a receiver's members, the
// package's other files): see the attack report's known gaps.

import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember

typealias U = Unit
typealias I = Int

var counter = 0

@Composable
fun misses() {
    val a = mutableStateOf<I>(1)
    val b = remember<U> { counter = 1 }
    val c: MutableState<Long> = mutableStateOf(0)
    if (counter > 0) mutableStateOf(2)
    val cc = if (counter > 0) mutableStateOf(2) else mutableStateOf(3)
    val dd = run { mutableStateOf(4) }
    val ii = remember { { mutableStateOf(9) } }
    val jj = listOf(mutableStateOf(10))
    val kk = mutableStateOf(11) to 1
    val ll = mutableStateOf(12) ?: 1
    val mm = mutableStateOf(13) as Any
    val nn = try { mutableStateOf(14) } finally {}
    val oo = when { else -> mutableStateOf(15) }
}

class Props {
    val c get() = mutableStateOf(3)
    val d: Any get() = mutableStateOf(4)
    fun f(): Any = mutableStateOf(6)
}

val topLambda = { mutableStateOf(2) }
fun topDefault(x: Any = mutableStateOf(3)) = x

@Composable fun expr2() = Unit
@Composable fun Expr3() = remember { 1 }

class ExtMember {
    fun String.mutableStateOf(v: Int) = v
    @Composable
    fun Use() {
        // The member extension needs a `String` receiver: this is the runtime's (lintel: unsure).
        val a = mutableStateOf(1)
    }
}

object Holder {
    fun remember(block: () -> Unit) = block()
}

@Composable
fun WithReceiver() {
    with(Holder) {
        // `Holder.remember`, through the lambda's receiver (lintel: the runtime's; over-reports).
        remember { counter = 4 }
    }
}
