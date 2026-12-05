package c20

import java.io.Closeable

class ResourceHolder {
    val resource: Closeable = object : Closeable {
        override fun close() { /* no-op */ }
    }
}
