package c16

import java.io.Closeable
fun foo(): Closeable? = null
fun test() { 
    foo()?.use { /* no-op */ }
    foo()!!.use { /* no-op */ }
}
