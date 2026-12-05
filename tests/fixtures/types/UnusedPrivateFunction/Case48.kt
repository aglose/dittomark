package c48

import kotlin.reflect.KProperty

class SingleAssign<String> {

    operator fun getValue(thisRef: Any?, property: KProperty<*>): kotlin.String {
        return ""
    }

    operator fun setValue(thisRef: Any?, property: KProperty<*>, value: String) {
    }
}
