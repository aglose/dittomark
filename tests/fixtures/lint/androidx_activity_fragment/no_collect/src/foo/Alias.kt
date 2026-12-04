package foo

import androidx.activity.compose.PredictiveBackHandler as Pbh
import androidx.compose.runtime.Composable

@Composable
fun Aliased() {
    Pbh { }
    Pbh { progress -> }
}
