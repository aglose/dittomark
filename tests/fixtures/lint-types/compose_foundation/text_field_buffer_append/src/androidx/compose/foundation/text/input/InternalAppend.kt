package androidx.compose.foundation.text.input

import android.annotation.SuppressLint

fun badCalls(buffer: TextFieldBuffer, nullable: TextFieldBuffer?, state: TextFieldState) {
    buffer.append("hello")
    buffer.append('c')
    buffer.append("hello", 0, 2)
    nullable?.append("safe")
    buffer.append("a").append("b")
    state.edit {
        append("implicit")
    }
}

fun TextFieldBuffer.badExtension() {
    append("ext")
    this.append("thisExt")
}

fun goodCalls(buffer: TextFieldBuffer, sb: StringBuilder, app: Appendable) {
    buffer.replace(0, 0, "ok")
    sb.append("ok")
    app.append("ok")

    @Suppress("TextFieldBufferInternalAppend")
    buffer.append("suppressed")

    @SuppressLint("TextFieldBufferInternalAppend")
    buffer.append("suppressedLint")
}
