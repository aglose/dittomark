package c32

import com.example.fromjava.OnlyDefaultMethods

fun main() {
    val x = object : OnlyDefaultMethods {
        override fun foo() {
            println()
        }
    }
}
