package c15

import java.io.Closeable
val myCloseable = object : Closeable {
    override fun close() {
        /* no-op */
    }
}.use { /* no-op */ }
