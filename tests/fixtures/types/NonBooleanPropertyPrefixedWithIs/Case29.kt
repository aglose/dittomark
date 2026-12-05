package c29

import kotlinx.coroutines.flow.StateFlow

interface Foo {
    val isBar: StateFlow<Boolean>
}
