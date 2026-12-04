package p.own

class Thread {
    companion object {
        fun setDefaultUncaughtExceptionHandler(h: Any?) {}
    }
}

fun use() {
    Thread.setDefaultUncaughtExceptionHandler(null)
}
