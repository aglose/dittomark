package adv

val `LocalBanana` = staticCompositionLocalOf { 1 }
val LocalBanana2 = compositionLocalOf<Int> { 1 }
val LocalWithType: ProvidableCompositionLocal<Int> = compositionLocalOf(structuralEqualityPolicy()) { 1 }
val Qualified = androidx.compose.runtime.compositionLocalOf { 1 }
val Parenthesized = (compositionLocalOf { 1 })
val Annotated = @Foo compositionLocalOf { 1 }
var VarLocal = compositionLocalOf { 1 }
val Delegated by lazy { compositionLocalOf { 1 } }
val Computed = compositionLocalWithComputedDefaultOf { 1 }
val Backticked = `compositionLocalOf` { 1 }
val GenericCallee = compositionLocalOf<Int>()
val Getter get() = compositionLocalOf { 1 }
val Nested = run { compositionLocalOf { 1 } }
val Called = compositionLocalOf { 1 }()

/** KDoc */
// comment
private val LocalWithDoc = staticCompositionLocalOf { 1 }

object Holder {
    val LocalInObject = staticCompositionLocalOf { 1 }

    val obj = object {
        val LocalInLiteral = staticCompositionLocalOf { 1 }
    }
}

class Owner {
    companion object {
        internal val LocalInCompanion = compositionLocalOf { 1 }
    }

    init {
        val LocalInInit = compositionLocalOf { 1 }
    }

    val withAccessor: Int
        get() {
            val LocalInGetter = compositionLocalOf { 1 }
            return 1
        }
}

enum class E {
    A {
        val LocalInEntry = compositionLocalOf { 1 }
    }
}

fun f(x: Any = run { val LocalInDefault = compositionLocalOf { 1 } }) {
    val localLower = compositionLocalOf { 1 }
    val (a, b) = compositionLocalOf { 1 }
    val lambda = { val LocalInLambda = compositionLocalOf { 1 } }
    "${run { val LocalInTemplate = compositionLocalOf { 1 } }}"
}

@Suppress("CompositionLocalAllowlist")
val LocalSuppressed = compositionLocalOf { 1 }
