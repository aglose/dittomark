package other

@Target(AnnotationTarget.FUNCTION, AnnotationTarget.TYPE, AnnotationTarget.PROPERTY_GETTER)
annotation class Composable

class CompositionLocal<T>

fun <T> compositionLocalOf(f: () -> T): CompositionLocal<T> = CompositionLocal()
