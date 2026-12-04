package p

import java.lang.Thread as JThread

fun aliased(h: JThread.UncaughtExceptionHandler) {
    JThread.setDefaultUncaughtExceptionHandler(h)
    Thread.setDefaultUncaughtExceptionHandler(h)
}
