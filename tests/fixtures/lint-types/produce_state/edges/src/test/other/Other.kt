package test.other

fun <T> produceState(initialValue: T, producer: suspend () -> Unit): T = initialValue
