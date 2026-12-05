package c38

import kotlinx.coroutines.flow.StateFlow
import java.util.concurrent.atomic.AtomicBoolean

interface Foo {
    val isBar: StateFlow<AtomicBoolean>
}
