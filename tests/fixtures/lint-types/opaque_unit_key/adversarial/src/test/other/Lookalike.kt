package test.other

fun remember(key1: Any?, calculation: () -> Int): Int = calculation()

fun LaunchedEffect(key1: Any?, block: () -> Unit) = block()

object Unit2

fun doOther() {}
