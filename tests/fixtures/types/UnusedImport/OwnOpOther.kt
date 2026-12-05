package own.opother

import own.decl.Box
import own.decl.component1
import own.decl.contains
import own.decl.getValue
import own.decl.invoke
import own.decl.plusAssign
import own.decl.provideDelegate
import own.decl.setValue
import own.decl.unaryMinus
import own.decl.with

fun other(a: Box, b: Box): Int {
    if (1 in a) println()
    a()
    a += 1
    val d by a
    val (e) = a
    val f = -a
    val g = a with b
    return d + e + f.v + g.v
}
