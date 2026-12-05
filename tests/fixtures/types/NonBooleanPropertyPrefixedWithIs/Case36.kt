package c36

import kotlinx.coroutines.flow.StateFlow

interface Foo {
    val isBar: () -> StateFlow<Boolean>
}
