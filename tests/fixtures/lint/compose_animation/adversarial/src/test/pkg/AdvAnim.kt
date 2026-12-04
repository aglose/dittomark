package test.pkg

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.Crossfade
import androidx.compose.animation.core.ArcAnimationSpec
import androidx.compose.animation.core.Transition
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateDp
import androidx.compose.animation.core.updateTransition
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.geometry.Offset

class Shadow {
    @Composable
    fun Crossfade(target: Int, content: @Composable (Int) -> Unit) {}

    @Composable
    fun Use(target: Int) {
        Crossfade(target) { BasicText("x") }
        AnimatedContent(target) { BasicText("x") }
    }

    @Composable
    fun AnimatedContent(target: Int, content: @Composable (Int) -> Unit) {}
}

@Composable
fun Names(target: Int, t: Transition<Int>) {
    Crossfade(target) { state -> BasicText("$state") }
    Crossfade(target) { state -> BasicText("${state}") }
    Crossfade(target) { state -> BasicText("") ; val f = ::state }
    Crossfade(target) { state -> BasicText(state.toString()) }
    Crossfade(target) { state -> BasicText("", label = state) }
    Crossfade(target) { state -> label@{ return@label } }
    Crossfade(target) { _ -> BasicText("") }
    Crossfade(target) { state: Int -> BasicText("") }
    Crossfade(target) { state -> /* state */ BasicText("") }
    Crossfade(target) { state -> BasicText("") /** [state] */ }
    Crossfade(target) { state -> fun(state: Int) = state }
    Crossfade(target) { state -> object { val state = 1 } }
    Crossfade(target) { state -> class Local(val state: Int) }
    Crossfade(target) { state -> listOf(1).forEach { BasicText("$it") } }
    Crossfade(target) { listOf(1).forEach { x -> BasicText("$it") } }
    Crossfade(target) { listOf(1).forEach { BasicText("") } ; it }
    Crossfade(target) @Composable { BasicText("") }
    Crossfade(target) l@{ BasicText("") }
    Crossfade(target, content = { BasicText("") })
    Crossfade(target, Modifier.Companion, content = { state -> BasicText("") })
    t.animateFloat { state -> 1f }
    t.animateFloat { 1f }
    t.animateFloat(label = "x") { state -> if (state == 1) 1f else 0f }
    t.animateFloat({ androidx.compose.animation.core.spring() }) { 1f }
    t.animateDp(targetValueByState = { s -> androidx.compose.ui.unit.Dp(1f) })
    with(t) { animateFloat { s -> 1f } }
    androidx.compose.animation.core.ArcAnimationSpec<Float>()
    ArcAnimationSpec<Offset>()
    ArcAnimationSpec<Offset?>()
    ArcAnimationSpec<Int>()
    ArcAnimationSpec<kotlin.Int>()
    ArcAnimationSpec<androidx.compose.ui.unit.Dp>()
    ArcAnimationSpec<String>(durationMillis = 1)
}

private val Modifier = androidx.compose.ui.Modifier
