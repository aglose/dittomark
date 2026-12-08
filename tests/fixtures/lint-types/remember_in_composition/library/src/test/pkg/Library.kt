package test.pkg

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.AnimationVector1D
import androidx.compose.animation.core.TwoWayConverter
import androidx.compose.animation.Animatable as ColorAnimatable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.MutableInteractionSource as MIS
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.movableContentOf
import androidx.compose.runtime.remember
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.graphics.Color

@Composable
fun Direct() {
    val a = Animatable(0f)
    val b = MutableInteractionSource()
    val c = FocusRequester()
    val d = androidx.compose.ui.focus.FocusRequester()
    val e = MIS()
    val f = ColorAnimatable(Color.Red)
    val g = TextFieldState()
    val h = TextFieldState("x")
    val i = movableContentOf { Text("") }
    val j = Animatable(0f, Float.VectorConverter)
}

@Composable
fun Text(s: String) {}

val Float.Companion.VectorConverter: TwoWayConverter<Float, AnimationVector1D> get() = TODO()

@Composable
fun Remembered() {
    val a = remember { Animatable(0f) }
    val b = remember(1) { MutableInteractionSource() }
    val c = remember { val x = FocusRequester(); x }
    val d = remember { listOf(1).map { FocusRequester() } }
    val e = remember { run { FocusRequester() } }
}

@Composable
fun Lambdas(content: @Composable () -> Unit, plain: () -> Unit) {
    LaunchedEffect(Unit) { val a = FocusRequester() }
    val list = listOf(1).map { FocusRequester() }
    val r = run { FocusRequester() }
    val l = { FocusRequester() }
    val cl: @Composable () -> Unit = { FocusRequester() }
    val cl2 = @Composable { FocusRequester() }
    Wrap { FocusRequester() }
    Plain { FocusRequester() }
    InlinePlain { FocusRequester() }
    fun local() { FocusRequester() }
    @Composable fun localC() { FocusRequester() }
    val o = object { val x = FocusRequester() }
    if (true) { FocusRequester() }
    FocusRequester().requestFocus()
}

@Composable
fun Wrap(content: @Composable () -> Unit) {}

fun Plain(block: () -> Unit) {}

inline fun InlinePlain(block: () -> Unit) { block() }

fun notComposable() {
    val a = FocusRequester()
    val b = Animatable(0f)
}

class Holder {
    val a = FocusRequester()
    @Composable
    fun Member() {
        val b = FocusRequester()
    }
    val c: FocusRequester
        @Composable get() = FocusRequester()
}

@Composable
fun DefaultArg(f: FocusRequester = FocusRequester()) {}

@Composable
fun Expr() = FocusRequester()

@Composable
@Suppress("RememberInComposition")
fun Suppressed() {
    val a = FocusRequester()
}

@Composable
@Suppress("UnrememberedAnimatable")
fun OldAnimatable() {
    val a = Animatable(0f)
    val b = FocusRequester()
}

@Composable
@Suppress("UnrememberedMutableInteractionSource")
fun OldMis() {
    val a = MutableInteractionSource()
    val b = FocusRequester()
    val c = Animatable(0f)
}

@Composable
fun NoInspection() {
    //noinspection UnrememberedMutableInteractionSource
    val a = MutableInteractionSource()
}
