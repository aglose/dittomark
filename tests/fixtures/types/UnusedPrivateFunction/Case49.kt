package c49

import kotlin.reflect.KProperty

class Test {
    private operator fun String.getValue(test: Test, prop: KProperty<*>): String {
        return "working"
    }

    private operator fun String.setValue(test: Test, prop: KProperty<*>, value: String) {
        error("setValue")
    }
}
