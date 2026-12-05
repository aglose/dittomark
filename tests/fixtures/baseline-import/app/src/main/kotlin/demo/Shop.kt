package demo

import java.util.*

class Shop(private val unused: Int) {
    companion object {
        val magic = 1337
        fun Other_Name() {
            println("x")
        }
    }

    fun total(prices: List<Int>): Int {
        var sum = 0
        for (p in prices) {
            sum += p * 42
        }
        try {
            sum = sum / 7
        } catch (e: Exception) {
        }
        return sum
    }

    /** Documented. */
    @Suppress("unused")
    fun <T> generic(a: T, b: Int = 3): String = "a" + "b"

    object Nested {
        fun again() {
            try {
                println(1)
            } catch (e: Exception) {
            }
        }
    }
}

enum class Kind(val label: String) {
    SMALL("s"),
    LARGE("l"),
}

class bad_name

fun String.Bad_Name(x: Int): Int {
    return x * 1234 + 1234
}
