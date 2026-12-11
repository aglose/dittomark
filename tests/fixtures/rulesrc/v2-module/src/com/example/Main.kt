package com.example

/**
 * A documented class.
 */
class Sigma(val id: Int) {
    // A leading comment on the property.
    val sigValue: String = "x"

    private val sigPrivate = 1

    /** KDoc on the function. */
    fun combine(a: Int, b: Int): Int = a + b

    fun single(a: Int) = a

    companion object {
        const val sigConst = 3
    }
}

object SigObject {
    val sigObj = "obj"
    fun pair(x: Int, y: String): String = "$x$y"
}

class Outer {
    class SigNested {
        val sigInner = 1
    }

    companion object Named {
        fun make(a: Int, b: Int, c: Int) = a + b + c
    }
}

fun topLevel(first: String, second: String) = first + second

val message = "the secret is here"
val unicode = "é😀 secret after wide characters"
val plain = "nothing"
val twice = "secret and secret"
