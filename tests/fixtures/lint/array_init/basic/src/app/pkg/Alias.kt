package app.pkg

import kotlin.IntArray as FooArray
import kotlin.LongArray as LA
import app.pkg.other.ShortArray

fun alias(n: Int) {
    val c7 = FooArray(n) { 0 }
    val c8 = LA(n) { 0 }
    val c9 = IntArray(n) { 0 }
    val d1 = ShortArray(n) { 0 }
    val d2 = DoubleArray(n) { 0.0 }
}
