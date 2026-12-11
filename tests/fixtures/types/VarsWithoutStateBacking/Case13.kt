package c13

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import kotlin.reflect.KProperty

class NonComposeDelegate {
    operator fun getValue(thisRef: Any?, property: KProperty<*>): Int = 0
    operator fun setValue(thisRef: Any?, property: KProperty<*>, value: Int) = Unit
}

@Composable
fun Example() {
    var count by NonComposeDelegate()
    count = 1
}
