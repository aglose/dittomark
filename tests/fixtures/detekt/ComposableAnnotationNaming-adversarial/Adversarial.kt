package adv

enum class Targets {
    @ComposableTargetMarker annotation Entry,
    @ComposableTargetMarker annotation EntryComposable,
    @ComposableTargetMarker Plain,
}

fun local() {
    @ComposableTargetMarker
    annotation class LocalMarker

    val o = object {
        @ComposableTargetMarker
        annotation class InObjectLiteral
    }
}

class Outer {
    companion object {
        @ComposableTargetMarker annotation class InCompanion
    }

    inner class Inner {
        @field:ComposableTargetMarker annotation class UseSite
    }
}

@ComposableTargetMarker<Int>
annotation class GenericMarker

@`ComposableTargetMarker`
annotation class BacktickedMarker

@ComposableTargetMarker /* c */ annotation class CommentBetween

/** KDoc */
// line
@Suppress("Unrelated")
@ComposableTargetMarker
private annotation class WithKDoc

@ComposableTargetMarker
annotation class `EndsComposable`

@ComposableTargetMarker
expect annotation class ExpectMarker

@ComposableTargetMarker
annotation
class SplitLines
