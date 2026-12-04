package p.own

import p.own.Thread

fun use2() {
    Thread.setDefaultUncaughtExceptionHandler(null)
}
