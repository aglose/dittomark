package c13

fun test() {
    val myCloseable = java.io.Closeable { /* no-op */ }.use { 1 } + 2
}
