package c31

import kotlinx.coroutines.flow.StateFlow

interface Foo {
    val isBar: StateFlow<Boolean?>
}
