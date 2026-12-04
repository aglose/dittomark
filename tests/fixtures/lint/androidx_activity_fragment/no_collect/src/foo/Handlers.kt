package foo

import androidx.activity.BackEventCompat
import androidx.activity.compose.PredictiveBackHandler
import androidx.compose.runtime.Composable
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.collect
import kotlinx.coroutines.flow.collectIndexed
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.map

// The detector's own tests.
@Composable
fun Test() {
    PredictiveBackHandler { progress -> }
}

@Composable
fun TestNoParam() {
    PredictiveBackHandler { }
}

@Composable
fun TestCollect() {
    PredictiveBackHandler { progress -> progress.collect() }
    PredictiveBackHandler { it.collect { } }
    PredictiveBackHandler { progress -> progress.collectIndexed { _, _ -> } }
    PredictiveBackHandler { progress -> progress.collectLatest { } }
}

@Composable
fun TestNoCollect() {
    PredictiveBackHandler { progress -> progress.map { it } }
    PredictiveBackHandler { it.map { x -> x } }
    PredictiveBackHandler { progress: Flow<BackEventCompat> -> progress.map { it } }
    PredictiveBackHandler { a -> !(a == a) }
}

@Composable
fun Arguments(enabled: Boolean) {
    PredictiveBackHandler(enabled) { progress -> }
    PredictiveBackHandler(enabled = enabled) { progress -> }
    PredictiveBackHandler(onBack = { progress -> })
    PredictiveBackHandler(enabled, { progress -> })
    PredictiveBackHandler(onBack = { progress -> progress.collect() }, enabled = true)
    PredictiveBackHandler(onBack = fun(p) { p.collect() })
    PredictiveBackHandler(onBack = l@{ progress -> })
    PredictiveBackHandler(onBack = ({ progress -> }))
    androidx.activity.compose.PredictiveBackHandler { }
}

@Composable
fun Shapes() {
    PredictiveBackHandler { (a) -> }
    PredictiveBackHandler { -> }
    PredictiveBackHandler { progress -> listOf(1).forEach { progress -> progress } }
    PredictiveBackHandler { progress -> listOf(1).forEach { it -> progress.collect() } }
    PredictiveBackHandler { it -> listOf(1).forEach { it -> it } }
    PredictiveBackHandler { it.map { x -> it } }
}

class Host {
    @Composable
    fun Content() {
        PredictiveBackHandler { p -> this@Host.toString() }
        PredictiveBackHandler { p -> super.toString() }
    }
}

@Composable
fun AnnotatedAndAmbiguous() {
    PredictiveBackHandler(onBack = @Suppress("UNUSED_ANONYMOUS_PARAMETER") { progress -> })
    PredictiveBackHandler(onBack = @Suppress("x") { })
    // `it` only inside a lambda without parameters: lint asks run's lambda type (none: it is the
    // outer `it`, referenced and collected). lintel does not decide such a case and reports nothing.
    PredictiveBackHandler { run { it.collect() } }
}
