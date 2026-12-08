package test.other

fun <T> retain(vararg keys: Any?, calculation: () -> T): T = calculation()
