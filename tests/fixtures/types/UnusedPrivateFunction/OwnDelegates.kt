package own.delegates

import kotlin.reflect.KProperty

class Provider {
    private operator fun String.provideDelegate(thisRef: Any?, prop: KProperty<*>): Lazy<String> = lazy { this }
    private operator fun Lazy<String>.getValue(thisRef: Any?, prop: KProperty<*>): String = value
    val x by "abc"
}

class Unrelated {
    private operator fun Int.getValue(thisRef: Any?, prop: KProperty<*>): Int = this
    val y by lazy { 1 }
}

class SingleGetValue {
    private operator fun Long.getValue(thisRef: Any?, prop: KProperty<*>): Long = this
}
