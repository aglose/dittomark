package p

class App {
    fun install(h: Thread.UncaughtExceptionHandler) {
        Thread.setDefaultUncaughtExceptionHandler(h)
    }
}
