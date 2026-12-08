package test.other

class Box<T>(val value: T)

fun <T> mutableStateOf(value: T): Box<T> = Box(value)

val o = mutableStateOf(mutableListOf(1))
