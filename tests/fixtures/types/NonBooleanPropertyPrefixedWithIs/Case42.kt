package c42

import kotlin.reflect.KProperty

interface Bar<A, B> {
    operator fun getValue(thisObj: Any?, property: KProperty<*>): B
    operator fun setValue(thisObj: Any?, property: KProperty<*>, value: B)
}

class Foo(bar: Bar<Int, Boolean>) {
    // resolves to Boolean
    var isEnabled by bar
}
