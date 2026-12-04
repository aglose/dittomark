package a . b.c

import kotlin .collections. List
import java.util.*

/**
 * A doc with a . dot and [String . length].
 */
class Cases {
    val a = "x" .length
    val b = "x". length
    val c = "x" . length
    val d = "x"
        .length
    val e = "x".
        length
    val f = listOf(1)
        .map { it }
        . filter { it > 0 }
    val g = "a.b . c" + "${a . toString()}"
    val h = 1.0 + .5 + 1. toDouble()
    val i = a /* c */ .toString()
    val j = a ./* c */toString()
    val k: kotlin . String = ""
    val l = a?.toString() ?. length
    val m = 1 .. 2
    val n = this . a
    val o = a	.toString()
    val p = a // comment
        .toString()
    val q = String :: class . java
    fun r() = super . hashCode()
}

fun kotlin . String.ext() = this .length

@Target(AnnotationTarget . CLASS)
annotation class Ann
