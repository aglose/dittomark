package c23

import t12.p.a
import t12.p.B6 // positive
import t12.p.B as B12 // positive
import t12.p2.B as B2
import t12.p.C
import t12.escaped.`when`
import t12.escaped.`foo` // positive
import t12.p.D

/** reference to [D] */
fun main() {
    println(a())
    C.call()
    fn(B2.NAME)
    `when`()
}

fun fn(s: String) {}
