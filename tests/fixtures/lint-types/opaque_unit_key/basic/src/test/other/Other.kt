package test.other

fun remember(key1: Any?, calculation: () -> Int): Int = calculation()

fun key(vararg keys: Any?, block: () -> Unit) = block()
