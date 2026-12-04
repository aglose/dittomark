// reports read only usage inside annotated string builder

import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.withStyle

$STRING_RESOURCE

@Composable
fun Example(style: SpanStyle): AnnotatedString {
    val text = stringResource(1)
    return buildAnnotatedString {
        withStyle(style) {
            append(text)
        }
    }
}
