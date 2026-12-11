package case21

import androidx.compose.runtime.Composable

interface Shape {
    companion object : Shape
}

class Named {
    companion object Factory
}

class Plain

@Composable
fun Content(shape: Shape) {}

@Composable
fun Takes(value: Any) {}

@Composable
fun CompanionArgument() = Content(Shape)

@Composable
fun CompanionDefault(shape: Shape = Shape) = Content(shape)

@Composable
fun QualifiedCompanion() = Content(Shape.Companion)

@Composable
fun NamedCompanion() = Takes(Named)

@Composable
fun NamedCompanionQualified() = Takes(Named.Factory)

@Composable
fun ClassReference() = Takes(Plain::class)

@Composable
fun Overloaded(value: String) {}

@Composable
@Deprecated("hidden", level = DeprecationLevel.HIDDEN)
fun Overloaded(value: String, extra: Int = 0) {}

@Composable
fun CallsOverloaded(value: String) = Overloaded(value)

@Composable
fun Defaulted(value: String, extra: Int = 0) {}

@Composable
fun Defaulted(value: String, extra: Long = 0L, more: Int = 1) {}

@Composable
fun CallsDefaulted(value: String) = Defaulted(value)
