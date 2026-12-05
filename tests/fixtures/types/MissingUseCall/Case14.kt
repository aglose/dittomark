package c14

import java.io.Closeable

val myCloseable = object : Closeable {
    override fun close() {
        /* no-op */
    }
}
