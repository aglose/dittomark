package p

class App {
    fun install(h: Thread.UncaughtExceptionHandler) {
        Thread.setDefaultUncaughtExceptionHandler(h)
        Thread.setDefaultUncaughtExceptionHandler { _, e -> println(e) }
        java.lang.Thread.setDefaultUncaughtExceptionHandler(h)
        Thread.currentThread().setUncaughtExceptionHandler(h)
        Thread.currentThread().uncaughtExceptionHandler = h
        Handlers.setDefaultUncaughtExceptionHandler(h)
    }
}

object Handlers {
    fun setDefaultUncaughtExceptionHandler(h: Thread.UncaughtExceptionHandler) {}
}

class Twice(val unit: Unit = Thread.setDefaultUncaughtExceptionHandler(null))
