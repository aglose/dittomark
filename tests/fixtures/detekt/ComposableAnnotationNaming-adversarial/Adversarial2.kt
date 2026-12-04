package adv2

@Suppress("ComposableAnnotationNaming")
@ComposableTargetMarker
annotation class Suppressed

enum class E {
    /** doc */
    @ComposableTargetMarker
    annotation Documented,
    @Suppress("ComposableAnnotationNaming") @ComposableTargetMarker annotation SuppressedEntry;
}
