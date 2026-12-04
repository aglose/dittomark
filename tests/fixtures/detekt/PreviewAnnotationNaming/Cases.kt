package fixtures.previewannotationnaming

// From the original's tests.
annotation class Banana

@Preview
annotation class PreviewBanana

@PreviewBanana
annotation class PreviewDoubleBanana

@Preview
@Preview
annotation class PreviewApple

@Preview
annotation class Banana2

@Preview
annotation class BananaPreviews

@BananaPreview
annotation class WithBananaPreviews

@Preview
@Preview
annotation class BananaPreview

// Any annotation whose text contains `Preview`, however written.
@androidx.compose.ui.tooling.preview.Preview(name = "x")
annotation class Qualified

@[Preview]
annotation class Grouped

@Previews
annotation class previewLower

@Deprecated("x") @MyPreviewThing
public annotation class WithModifiers

/** Doc. */
@Preview
annotation class Documented

// Not annotation classes, or no preview annotation.
@Preview
class NotAnAnnotation

@Preview
interface NotAnAnnotationEither

@Composable
annotation class NoPreview

@Preview
object NotAClass

class Outer {
    @Preview
    annotation class Nested
}

@Preview
@Suppress("PreviewAnnotationNaming")
annotation class Suppressed
