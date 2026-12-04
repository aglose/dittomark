package com.example

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember

var counter = 0

class Box {
    var value = 0
    val list = mutableListOf<Int>()
    operator fun plusAssign(i: Int) {}
}

fun sideEffect() {}

@Composable
fun Remembers(box: Box, flag: Boolean) {
    remember { counter = 1 }
    remember(box) { box.value = 2 }
    remember(box, flag) { box.value = 2 }
    remember(box, flag, 1) { box.value = 2 }
    remember(box, flag, 1, 2) { box.value = 2 }
    remember { counter += 1 }
    remember { box.list += 1 }
    remember { box += 1 }
    remember { counter-- ; counter = 0 }
    remember { }
    remember<Unit> { 42 }
    remember<Unit> { counter = 3 }
    remember<kotlin.Unit> { }
    remember<Unit>(box) { }
    remember { for (i in 0..1) counter = i }
    remember { while (false) {} }
    remember { do {} while (false) }
    remember { val x = 1 }
    remember { fun local() {} }
    remember { class Local }
    remember { Unit }
    remember { kotlin.Unit }
    remember { counter }
    remember { counter++ }
    remember { sideEffect().toString() }
    remember { return@remember }
    remember { if (flag) counter = 1 }
    remember { if (flag) counter = 1 else counter = 2 }
    remember { when { flag -> counter = 1 } }
    remember { (counter) }
    remember { box.value = 1; 5 }
    remember(calculation = { counter = 7 })
    remember(box, calculation = { counter = 8 })
    remember({ counter = 9 })
    remember { counter = 10 }.toString()
    androidx.compose.runtime.remember { counter = 11 }
    remember { -> counter = 12 }
    remember label@{ counter = 13 }
    remember @Suppress("x") { counter = 14 }
    remember { box.list[0] = 1 }
    remember<Any> { counter = 15 }
    remember<Unit?> { }
    remember { if (flag) return@remember 5; counter = 16 }
    remember { if (flag) { counter = 1 } else { val x = 2 } }
    remember { if (flag) counter = 1 else 5 }
    remember { when (flag) { true -> counter = 1; false -> {} } }
    remember { when (flag) { true -> counter = 1; false -> 5 } }
    remember { throw IllegalStateException() }
    remember { object : Any() {} }
    remember { fun() {} }
    remember { (Unit) }
}

@Composable
fun Positions(box: Box) {
    val unused = remember { counter = 1 }
    val typed: Unit = remember { counter = 2 }
    val any: Any = remember { counter = 3 }
    val nullable: Unit? = remember { counter = 4 }
    run { remember { counter = 5 } }
    val r = run { remember { counter = 6 } }
    if (box.value > 0) remember { counter = 7 } else Unit
    remember { counter = 8 }
}

@Composable
fun Last(box: Box) = remember { counter = 1 }

@Composable
fun LastTyped(box: Box): Unit = remember { counter = 1 }
