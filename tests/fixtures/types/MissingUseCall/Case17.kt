package c17

import java.io.Closeable
class Bar {
    fun foo(): Closeable? = null
}
fun test(bar: Bar?) {
    bar?.foo()?.use { /* no-op */ }
    bar?.foo()!!.use { /* no-op */ }
}
