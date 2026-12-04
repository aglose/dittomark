package a

@ComposableTargetMarker(description = "Glance")
annotation class GlanceComposable

@ComposableTargetMarker(description = "Map")
@Retention(AnnotationRetention.BINARY)
annotation class MapThing

@androidx.compose.runtime.ComposableTargetMarker
annotation class QualifiedMarker

@[ComposableTargetMarker Retention(AnnotationRetention.BINARY)]
annotation class GroupedMarker

@MyComposableTargetMarkerAlias
annotation class ContainsMarker

/** Docs. */
@ComposableTargetMarker
annotation class `Spaced Name`

@ComposableTargetMarker
class NotAnAnnotation

@ComposableTargetMarker
interface NotAnAnnotationEither

annotation class NoMarker

@ComposableTargetMarker
annotation class EndsWithComposable

@ComposableTargetMarker
annotation class composableLower

object Holder {
    @ComposableTargetMarker
    annotation class Nested
}

@Composable
@ComposableTargetMarker
annotation class SecondAnnotation
