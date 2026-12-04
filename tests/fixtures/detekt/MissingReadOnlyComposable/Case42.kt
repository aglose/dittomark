// does not report read only usage with non read only composable operator

package androidx.compose.ui.text

class AnnotatedString(val text: String)

class SpanStyle

typealias AnnotatedStringBuilder = StringBuilder

inline fun buildAnnotatedString(builder: AnnotatedStringBuilder.() -> Unit): AnnotatedString =
    AnnotatedString(StringBuilder().apply(builder).toString())

inline fun <R : Any> AnnotatedStringBuilder.withStyle(style: SpanStyle, block: AnnotatedStringBuilder.() -> R): R =
    block()
