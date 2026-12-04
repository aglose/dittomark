package a

val LocalA = staticCompositionLocalOf { 1 }
val LocalB = compositionLocalOf<Int> { 1 }
val LocalC = compositionLocalWithComputedDefaultOf { 1 }
val NotLocal = compositionLocalOf { 1 }
var LocalVar = compositionLocalOf { 1 }
val LocalDelegated by compositionLocalOf { 1 }
val LocalQualified = androidx.compose.runtime.compositionLocalOf { 1 }
val LocalTyped: ProvidableCompositionLocal<Int> = staticCompositionLocalOf { 1 }
val `LocalBackticked` = compositionLocalOf { 1 }
val LocalOther = otherLocalOf { 1 }
val LocalParenthesized = (compositionLocalOf { 1 })
private val LocalPrivate = compositionLocalOf { 1 }
val localLower = compositionLocalOf { 1 }

class Holder {
    val LocalMember = compositionLocalOf { 1 }
    companion object {
        val CompanionLocal = staticCompositionLocalOf { 1 }
    }
}

fun f() {
    val LocalInFunction = compositionLocalOf { 1 }
    val (a, b) = compositionLocalOf { 1 }
}

/** Docs. */
val LocalDocumented = compositionLocalOf { 1 }
