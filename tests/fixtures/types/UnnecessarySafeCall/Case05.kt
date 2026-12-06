package c5

import com.sample.function.from.outside

fun test(s: String) {
    val a = outside()
    val b = a?.plus(42)
}
