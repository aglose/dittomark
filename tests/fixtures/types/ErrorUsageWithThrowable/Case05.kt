package c5

import java.lang.System

fun foo() {
    val illegalStateExceptionJava = kotlin.IllegalStateException("")
    val throwableJava = kotlin.Throwable("")
    when(System.currentTimeMillis() % 4) {
        0L -> error(illegalStateExceptionJava)
        1L -> error(throwableJava)
    }
}
