package test.pkg

import androidx.compose.animation.CustomizedLookaheadAnimationVisualDebugging
import androidx.compose.animation.LookaheadAnimationVisualDebugging
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

@Composable
fun Debugging() {
    LookaheadAnimationVisualDebugging {
    }
    CustomizedLookaheadAnimationVisualDebugging(Color.Red) {
    }
    androidx.compose.animation.LookaheadAnimationVisualDebugging(isEnabled = true) { }
}
