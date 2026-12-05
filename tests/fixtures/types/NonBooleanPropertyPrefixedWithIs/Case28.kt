package c28

import kotlinx.coroutines.flow.StateFlow

interface Foo {
    val isBar: StateFlow<Boolean>
}
