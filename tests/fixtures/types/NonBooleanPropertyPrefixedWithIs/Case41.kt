package c41

import kotlin.reflect.KProperty

interface MutableState<T> {
    operator fun getValue(thisObj: Any?, property: KProperty<*>): T
    operator fun setValue(thisObj: Any?, property: KProperty<*>, value: T)
}

fun <T> mutableStateOf(value: T): MutableState<T> { TODO("stub") }

class Foo {
    // resolves to Boolean
    var isDelegatedBar by mutableStateOf(false)
    // resolves to MutableState<Boolean>
    var isDirectBar = mutableStateOf(false)
}
