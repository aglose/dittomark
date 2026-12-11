package c7

import androidx.compose.runtime.Composable
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.buildAnnotatedString

@Composable
fun Example(): AnnotatedString = buildAnnotatedString {
    var tag = "title"
    append(tag)
}
