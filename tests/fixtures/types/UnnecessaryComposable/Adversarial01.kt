package adv1

import advshared.SharedEmitter
import advshared.plainField
import advshared.plainHelper
import advshared.plainProp
import advshared.sharedComposableProp
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State

// A function that is not composable but returns a composable function type.
fun provider(): @Composable () -> Unit = {}

@Composable
fun CallsProvider() {
    provider()
}

@Composable
fun CallsProvided() {
    provider()()
}

@Composable
fun CallsShared() {
    SharedEmitter()
}

@Composable
fun ReadsSharedProp(): Int = sharedComposableProp

@Composable
fun CallsPlainHelper(): Int = plainHelper() + plainProp + plainField

@Composable
fun PrintsOnly() {
    println("x")
}

@Composable
fun ReturnsUnit() = Unit

@androidx.compose.runtime.Composable
fun FullyQualified(): Int = 1

@Composable
fun Outer() {
    @Composable
    fun Inner(): Int = 2
    Inner()
}

@Composable
fun LocalPlain(): Int {
    fun helper(): Int = 3
    return helper()
}

class Holder(val content: @Composable () -> Unit, val state: State<Int>)

@Composable
fun InvokesHolder(holder: Holder) {
    holder.content.invoke()
}

@Composable
fun CallsHolderContent(holder: Holder) {
    holder.content()
}

@Composable
fun ReadsHolderState(holder: Holder): Int = holder.state.value

@get:Composable
val annotatedGetter: Int
    get() = 4

@Composable
fun ReadsAnnotatedGetter(): Int = annotatedGetter

@Composable
fun Smart(value: Any): Int = if (value is State<*>) (value.value as Int) else 0

@Composable
fun WithDefault(value: Int = plainHelper()): Int = value

@Composable
fun LambdaStatement() {
    val block = { SharedEmitter() }
    println(block)
}

object Helpers {
    @Composable
    fun InObject(): Int = 5
}

interface WithDefaultMethod {
    @Composable
    fun Content(): Int = 6
}

@Composable
fun AnonymousInside() {
    val f = fun() { println("a") }
    f()
}

/** Documented. */
@Composable
fun Documented(): Int = 7

// A plain comment.
@Composable
fun Commented(): Int = 8

@Composable
fun TodoBody(): Int = TODO()

@Composable
fun UsesLocalVal(): Int {
    val x = 1
    return x.plus(2)
}
