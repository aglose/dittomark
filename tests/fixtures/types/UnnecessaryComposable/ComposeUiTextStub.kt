package androidx.compose.ui.text

// A stand-in for what the cases use of compose-ui-text, as compose-rules' tests fake it.

class AnnotatedString

class LinkAnnotation

class SpanStyle

class AnnotatedStringBuilder {
    fun append(value: String) = Unit
}

fun buildAnnotatedString(builder: AnnotatedStringBuilder.() -> Unit): AnnotatedString {
    AnnotatedStringBuilder().builder()
    return AnnotatedString()
}

fun AnnotatedStringBuilder.withStyle(style: SpanStyle, block: AnnotatedStringBuilder.() -> Unit) {
    block()
}

fun AnnotatedStringBuilder.withLink(link: LinkAnnotation, block: AnnotatedStringBuilder.() -> Unit) {
    block()
}

fun AnnotatedStringBuilder.withAnnotation(
    tag: String,
    annotation: String,
    block: AnnotatedStringBuilder.() -> Unit,
) {
    block()
}
