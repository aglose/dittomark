package c4

import java.lang.System

fun foo() {
    val illegalStateExceptionJava = java.lang.IllegalStateException("")
    val throwableJava = java.lang.Throwable("")
    when(System.currentTimeMillis() % 4) {
        0L -> error(illegalStateExceptionJava)
        1L -> error(throwableJava)
    }
}
