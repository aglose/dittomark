package c30

import kotlinx.coroutines.flow.StateFlow

interface Foo {
    val isBar: StateFlow<String>
}
