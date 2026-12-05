package c6

import com.sample.function.from.outside

fun test(s: String) {
    val a : Int? = outside()
    val b = a?.plus(42)
}
