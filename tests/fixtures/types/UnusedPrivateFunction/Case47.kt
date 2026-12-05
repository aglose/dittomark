package c47

import kotlin.reflect.KProperty

class Test {
    var delegated by "Hello"

    private operator fun String.getValue(test: Test, prop: KProperty<*>): String {
        return "working"
    }

    private operator fun String.setValue(test: Test, prop: KProperty<*>, value: String) {
        error("setValue")
    }
}
