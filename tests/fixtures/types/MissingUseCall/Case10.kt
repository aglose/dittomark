package c10

fun test() {
    val myCloseable = java.io.Closeable { /* no-op */ }.use { /* no-op */ }
}
