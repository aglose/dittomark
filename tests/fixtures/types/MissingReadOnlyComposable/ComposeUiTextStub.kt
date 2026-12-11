package androidx.compose.ui.text

// A stand-in for what the cases use of compose-ui-text, as compose-rules' tests fake it.

class AnnotatedString(val text: String)

class SpanStyle

class LinkAnnotation

typealias AnnotatedStringBuilder = StringBuilder

inline fun buildAnnotatedString(builder: AnnotatedStringBuilder.() -> Unit): AnnotatedString =
    AnnotatedString(StringBuilder().apply(builder).toString())

inline fun <R : Any> AnnotatedStringBuilder.withStyle(style: SpanStyle, block: AnnotatedStringBuilder.() -> R): R =
    block()
