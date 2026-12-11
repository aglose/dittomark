package c31

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.buildAnnotatedString

val LocalText = compositionLocalOf { "text" }

@Composable
fun Example(): AnnotatedString = buildAnnotatedString {
    append(LocalText.current)
}
