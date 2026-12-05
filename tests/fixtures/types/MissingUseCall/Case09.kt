package c9

import java.io.Closeable

fun test() {
    val myCloseable = Closeable { /* no-op */ }.use { /* no-op */ }
}
