package c6

external class Bugsnag {
    companion object {
        fun start(value: Int)
        fun notify(error: String)
    }
}
