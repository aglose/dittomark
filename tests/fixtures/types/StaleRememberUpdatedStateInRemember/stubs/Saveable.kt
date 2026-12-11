package androidx.compose.runtime.saveable

import androidx.compose.runtime.Composable

@Composable
fun <T> rememberSaveable(vararg keys: Any?, calculation: () -> T): T = calculation()

@Composable
fun <T> rememberSaveable(key: String?, calculation: () -> T): T = calculation()

@Composable
fun <T> rememberSaveable(inputs: Array<Any?>, init: () -> T): T = init()

@Composable
fun <T> rememberSaveable(key: String?, init: () -> T, unused: Unit = Unit): T = init()

@Composable
fun <T> rememberSaveable(calculation: () -> T): T = calculation()
