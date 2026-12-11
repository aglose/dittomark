package c32

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.withAnnotation
import androidx.compose.ui.text.withLink
import androidx.compose.ui.text.withStyle

val LocalText = compositionLocalOf { "text" }

@Composable
fun StyleExample(style: SpanStyle): AnnotatedString = buildAnnotatedString {
    withStyle(style) {
        append(LocalText.current)
    }
}

@Composable
fun LinkExample(link: LinkAnnotation): AnnotatedString = buildAnnotatedString {
    withLink(link) {
        append(LocalText.current)
    }
}

@Composable
fun AnnotationExample(): AnnotatedString = buildAnnotatedString {
    withAnnotation("tag", "annotation") {
        append(LocalText.current)
    }
}
