package com.example.something.quite.long.indeed

import com.example.something.quite.long.indeed.Foo
import com.example.other.Bar // a comment after the import directive
import com.example.other.Baz /* block comment after import */

// A comment line that is longer than forty characters in all.
/* A block comment line longer than forty characters in all. */

/**
 * A KDoc line that is longer than forty characters, well beyond.
 */
fun short() = 1

val aVeryLongPropertyName = "and a value long enough"
val x = 1 // an end of line comment that makes it long

fun f(a: Int,
      b: Int) = a + b + 1000000000 + 2000000000 + 3000000000

val raw = """
    a raw string line that is longer than forty characters
"""

val rawOneLine = """a raw string on one line that is long"""

val call = listOf(
    "a string alone on its line that is longer than forty",
    "a string alone on its line that is longer than forty"
)

val call2 = listOf(
    1, "a string not alone on its line that is long enough",
)

val templ = "a template ${listOf(1, 2, 3)} with more and more text"

fun `a backticked function name that is long`() = 1

val é = "unicode characters ééééééééééééééééééééééééééééé"
val emoji = "x😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀"

class A {
    fun g() {
        val y = 1 + 2 + 3 + 4 + 5 + 6 + 7 + 8 + 9
    }   
    val z = 1 + 2 + 3 + 4 + 5 + 6 + 7 + 8 + 9 + 10
}

/* a block comment
   spanning lines */ val after = 1 + 2 + 3 + 4 + 5 + 6

val before = 1 /* a block comment spanning
   lines */
val q = 1



val afterBlank = 1 + 2 + 3 + 4 + 5 + 6 + 7 + 8 + 9

@Suppress("ktlint:standard:max-line-length")
val suppressed = 1 + 2 + 3 + 4 + 5 + 6 + 7 + 8 + 9

val last = 1 + 2 + 3 + 4 + 5 + 6 + 7 + 8 + 9 + 10