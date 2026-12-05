package c35

import kotlinx.coroutines.flow.MutableStateFlow

class Foo {
    // no explicit type annotation
    val isBar = MutableStateFlow(false)

    // with explicit type annotation
    val isBaz: MutableStateFlow<Boolean> = MutableStateFlow(true)
}
