package test.pkg

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.Crossfade
import androidx.compose.animation.SharedTransitionScope
import androidx.compose.animation.animateColor
import androidx.compose.animation.core.animateDp
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateInt
import androidx.compose.animation.core.animateValue
import androidx.compose.animation.core.VectorConverter
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.updateTransition
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp

@Composable
fun Content(target: Int, flag: Boolean, pair: Pair<Int, Int>) {
    AnimatedContent(target) { BasicText("x") }
    AnimatedContent(target) { BasicText("$it") }
    AnimatedContent(target) { state -> BasicText("x") }
    AnimatedContent(target) { state -> BasicText("$state") }
    AnimatedContent(targetState = target, label = "x") { BasicText(it.toString()) }
    AnimatedContent(target, content = { BasicText("x") })
    AnimatedContent(target, contentKey = { 1 }) { BasicText("$it") }
    AnimatedContent(target, contentKey = { s -> s }) { _ -> BasicText("") }
    AnimatedContent(target) { run { BasicText("$it") } }
    AnimatedContent(target) { state -> listOf(1).map { state -> state } }
    AnimatedContent(target) { state -> listOf(1).map { x -> state } }
    AnimatedContent(target) { `state` -> BasicText("${state}") }
    AnimatedContent(target) { state -> BasicText("", Modifier, state = 1) }
    AnimatedContent(target) {
        // nothing
    }
    AnimatedContent(target, Modifier) { BasicText(it.toString()) }
    AnimatedContent(target, Modifier, { (fadeIn()) togetherWith fadeOut() }) { BasicText("") }
    androidx.compose.animation.AnimatedContent(target) { }
    AnimatedContent(target) { val g: (Int) -> Unit = { BasicText("$it") } }
    AnimatedContent(target) { val g = { BasicText("$it") } }
    AnimatedContent(target) { state -> run state@{ BasicText("") } }
    AnimatedContent(target) { state -> val g = fun(state: Int) = state }
    AnimatedContent(pair) { (a, b) -> BasicText("") }
    AnimatedContent(target) { -> BasicText("") }
    AnimatedContent(target) { state: Int -> BasicText("") }
    val t = updateTransition(flag)
    t.AnimatedContent { BasicText("x") }
    t.AnimatedContent(contentKey = { 1 }) { BasicText("$it") }
    t.AnimatedContent(Modifier) { }
    Crossfade(target) { }
    Crossfade(target) { BasicText("$it") }
    Crossfade(targetState = target, label = "") { s -> }
    Crossfade(target, content = { })
    Crossfade(target, Modifier) { value -> BasicText("") }
    t.Crossfade { }
    SharedTransitionScope { BasicText("") }
    SharedTransitionScope { modifier -> BasicText("", modifier) }
    SharedTransitionScope { m -> }
    SharedTransitionScope(content = { BasicText("", it) })
    t.animateFloat(label = "") { 1f }
    t.animateFloat { s -> if (s) 1f else 0f }
    t.animateDp(transitionSpec = { spring() }) { 1.dp }
    t.animateColor { Color.Red }
    t.animateColor(targetValueByState = { if (it) Color.Red else Color.Blue })
    t.animateInt { 1 }
    t.animateValue(Int.VectorConverter) { 1 }
    t.animateValue(Int.VectorConverter, label = "") { s -> if (s) 1 else 2 }
    val i = rememberInfiniteTransition()
    i.animateColor(Color.Red, Color.Blue, androidx.compose.animation.core.infiniteRepeatable(androidx.compose.animation.core.tween(1)))
}

private infix fun Any.togetherWith(other: Any) = this
private fun fadeIn() = 1
private fun fadeOut() = 2
