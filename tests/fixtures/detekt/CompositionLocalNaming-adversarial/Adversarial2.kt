package adv2

fun f(x: Any) {
    when (val SubjectLocal = compositionLocalOf { 1 }) {
        else -> {}
    }
    for (x in compositionLocalOf { 1 }) {}
}

class Holder(@Suppress("x") val CtorProp: Any = compositionLocalOf { 1 }) {
    @Suppress("CompositionLocalNaming")
    val suppressedOne = compositionLocalOf { 1 }
}

@Suppress("CompositionLocalNaming")
object AllSuppressed {
    val inner = compositionLocalOf { 1 }
}

val withEmoji😀 = compositionLocalOf { 1 }
