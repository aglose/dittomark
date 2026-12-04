package foo.other

import androidx.compose.runtime.Composable

@Composable
fun PredictiveBackHandler(onBack: suspend (Int) -> Unit) {}

@Composable
fun Mine() {
    PredictiveBackHandler { }
}
