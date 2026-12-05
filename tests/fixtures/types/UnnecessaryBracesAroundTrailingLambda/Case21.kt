package c21

fun runSuspend(block: suspend () -> Unit) {}

fun println() {}

fun usage() {
    runSuspend({ println() })
}
