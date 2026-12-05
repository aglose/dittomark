package c30

import com.example.fromjava.SamWithDefaultMethods

fun main() {
    val x = object : SamWithDefaultMethods {
        override fun foo() {
            println()
        }
    }
}
