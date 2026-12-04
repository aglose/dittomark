package com.example

import androidx.compose.runtime.Composable

annotation class Marker

// One composable lambda parameter: called `content`, and last.
@Composable
fun Good(text: String, content: @Composable () -> Unit) {}

@Composable
fun BadName(text: String, body: @Composable () -> Unit) {}

@Composable
fun BadPosition(content: @Composable () -> Unit, text: String) {}

@Composable
fun BadBoth(body: @Composable () -> Unit, text: String) {}

@Composable
fun OnlyParameter(body: @Composable () -> Unit) {}

// A lambda that takes arguments may have any name, but still comes last.
@Composable
fun WithArgs(text: String, itemContent: @Composable (Int) -> Unit) {}

@Composable
fun WithArgsNotLast(itemContent: @Composable (Int) -> Unit, text: String) {}

@Composable
fun WithNamedArgs(text: String, itemContent: @Composable (index: Int) -> Unit) {}

// A receiver is not an argument.
@Composable
fun Receiver(text: String, body: @Composable String.() -> Unit) {}

@Composable
fun ReceiverWithArgs(text: String, body: @Composable String.(Int) -> Unit) {}

@Composable
fun ReturnsValue(body: @Composable () -> Int, text: String) {}

// Two composable lambdas, or none: no rule.
@Composable
fun Two(a: @Composable () -> Unit, b: @Composable () -> Unit, c: Int) {}

@Composable
fun TwoOneNullable(a: @Composable () -> Unit, b: (@Composable () -> Unit)?, c: Int) {}

@Composable
fun NonComposableLambda(body: () -> Unit, text: String) {}

@Composable
fun SuspendLambda(body: suspend () -> Unit, text: String) {}

@Composable
fun NoLambda(body: String, text: String) {}

@Composable
fun NoParameters() {}

// Other lambdas do not count, wherever they are.
@Composable
fun MixedLambdas(onClick: () -> Unit, body: @Composable () -> Unit, text: String) {}

@Composable
fun TrailingNonComposableLambda(body: @Composable () -> Unit, onClick: () -> Unit) {}

@Composable
fun TrailingNonComposableLambdaContent(content: @Composable () -> Unit, onClick: () -> Unit) {}

// Nullable function types, and where the annotation can be.
@Composable
fun Nullable(text: String, body: (@Composable () -> Unit)?) {}

@Composable
fun NullableNotLast(body: (@Composable () -> Unit)? = null, text: String) {}

@Composable
fun ParenType(body: (@Composable () -> Unit), text: String) {}

@Composable
fun AnnotatedOutsideParens(body: @Composable (() -> Unit), text: String) {}

@Composable
fun AnnotatedOutsideNullable(body: @Composable (() -> Unit)?, text: String) {}

@Composable
fun DoublyNullable(body: (@Composable () -> Unit)??, text: String) {}

@Composable
fun FqAnnotation(body: @androidx.compose.runtime.Composable () -> Unit, text: String) {}

@Composable
fun ComposableWithOtherAnnotation(body: @Marker @Composable () -> Unit, text: String) {}

@Composable
fun OtherAnnotationOnly(body: @Marker () -> Unit, text: String) {}

// The annotation on the default value counts too.
@Composable
fun DefaultValue(body: @Composable () -> Unit = {}, text: String = "") {}

@Composable
fun LambdaDefaultAnnotated(body: () -> Unit = @Composable {}, text: String = "") {}

@Composable
fun AnonymousFunctionDefault(body: () -> Unit = @Composable fun() {}, text: String = "") {}

@Composable
fun DefaultTwoAnnotations(body: () -> Unit = @Marker @Composable {}, text: String = "") {}

@Composable
fun DefaultTwoAnnotationsOtherOrder(body: () -> Unit = @Composable @Marker {}, text: String = "") {}

@Composable
fun DefaultOtherAnnotation(body: () -> Unit = @Marker {}, text: String = "") {}

@Composable
fun DefaultParenthesized(body: () -> Unit = (@Composable {}), text: String = "") {}

@Composable
fun DefaultAnnotatedParenthesized(body: () -> Unit = @Composable ({}), text: String = "") {}

@Composable
fun DefaultLabeled(body: () -> Unit = l@ @Composable {}, text: String = "") {}

@Composable
fun DefaultNotLambda(body: () -> Unit = @Composable noop, text: String = "") {}

val noop: () -> Unit = {}

// A type alias is not a function type to the detector.
typealias Content = @Composable () -> Unit

@Composable
fun Aliased(body: Content, text: String) {}

// Only functions that return Unit.
@Composable
fun returnsInt(body: @Composable () -> Unit, text: String): Int = 1

@Composable
fun ExplicitUnit(body: @Composable () -> Unit, text: String): Unit {}

@Composable
fun NullableUnitReturn(body: @Composable () -> Unit, text: String): Unit? = null

@Composable
fun returnsNullableInt(body: @Composable () -> Unit, text: String): Int? = null

// Only composable functions.
fun NotComposable(body: @Composable () -> Unit, text: String) {}

// The shape of the function does not matter.
@Composable
fun String.Ext(body: @Composable () -> Unit) {}

@Composable
fun String.ExtNotLast(body: @Composable () -> Unit, x: Int) {}

@Composable
fun String.ExtGood(x: Int, content: @Composable () -> Unit) {}

@Composable
fun Vararg(body: @Composable () -> Unit, vararg text: String) {}

@Composable
fun `backtick`(`my body`: @Composable () -> Unit, text: String) {}

@Composable
fun `backtick content`(`content`: @Composable () -> Unit, text: String) {}

@Composable
fun ModifiersOnParam(crossinline body: @Composable () -> Unit, text: String) {}

@Composable
inline fun <reified T> Generic(noinline body: @Composable () -> Unit, text: T) {}

@Composable
operator fun Int.invoke(body: @Composable () -> Unit, text: String) {}

@Composable
@JvmOverloads
fun Overloads(body: @Composable () -> Unit, x: Int = 1, y: Int = 2) {}

@Composable
fun TrailingComma(
    body: @Composable () -> Unit,
    text: String,
) {}

interface Slots {
    @Composable
    fun Slot(body: @Composable () -> Unit, text: String)

    @Composable
    fun GoodSlot(text: String, content: @Composable () -> Unit)
}

// An override is checked like any other function.
class SlotsImpl : Slots {
    @Composable
    override fun Slot(body: @Composable () -> Unit, text: String) {}

    @Composable
    override fun GoodSlot(text: String, content: @Composable () -> Unit) {}

    @Composable
    fun Member(body: @Composable () -> Unit, text: String) {}

    companion object {
        // Two methods to lint, each reported.
        @Composable
        @JvmStatic
        fun Static(body: @Composable () -> Unit, text: String) {}

        @Composable
        @JvmStatic
        fun StaticGood(text: String, content: @Composable () -> Unit) {}

        @Composable
        fun InCompanion(body: @Composable () -> Unit, text: String) {}
    }
}

object SlotObject {
    @Composable
    @JvmStatic
    fun StaticInObject(body: @Composable () -> Unit, text: String) {}
}

// A local function is not a method.
@Composable
fun Outer() {
    @Composable
    fun Local(body: @Composable () -> Unit, text: String) {}

    val anonymous = @Composable fun(body: @Composable () -> Unit, text: String) {}
}
