package c22

fun runSuspend(block: suspend () -> Unit) {}

fun println() {}

fun usage() {
    runSuspend { println() }
}
