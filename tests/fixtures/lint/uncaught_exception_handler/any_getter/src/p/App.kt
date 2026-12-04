package p

class App {
    fun install(h: Thread.UncaughtExceptionHandler) {
        Thread.setDefaultUncaughtExceptionHandler(h)
        Registry.getDefaultUncaughtExceptionHandler()
    }
}

object Registry {
    fun getDefaultUncaughtExceptionHandler(): Any? = null
}
