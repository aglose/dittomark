package c37

import kotlinx.coroutines.flow.StateFlow

interface Foo {
    val isBar: (String) -> StateFlow<Boolean>
}
