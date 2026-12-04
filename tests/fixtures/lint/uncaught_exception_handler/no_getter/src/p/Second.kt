package p

fun second(h: Thread.UncaughtExceptionHandler?) {
    Thread.setDefaultUncaughtExceptionHandler(h)
}
