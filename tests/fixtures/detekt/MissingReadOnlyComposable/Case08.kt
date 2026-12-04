// does not report composition local current read with ordinary operator receiver call

class Locals {
    operator fun get(index: Int): CompositionLocal<Int> = compositionLocalOf { index }
}

@Composable
fun Example(locals: Locals): Int = locals[0].current
