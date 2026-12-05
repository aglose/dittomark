package c40

import kotlinx.coroutines.flow.StateFlow

typealias BoolStateFlow = StateFlow<Boolean>

interface Foo {
    val isBar: BoolStateFlow
}
