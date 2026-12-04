#!/usr/bin/env kotlin TODO: shebang of a script
import kotlin.math.abs

// TODO: top of the script
val xs = listOf(1, 2)

fun scriptFun()
    = 1

fun constant() = 2

fun withReturn(): Int {
    return abs(-3)
}

val getter: Int
    get() {
        return 4
    }

for (x in xs)
    println(x)

for (x in xs) {
    if (x > 1) break
    if (x > 2) continue
}

do
    println()
while (xs.isEmpty())
println()

xs.map { it -> it }
xs.mapIndexed { it, b -> it + b }

@Suppress("ForbiddenComment")
fun suppressed() = Unit // TODO: trailing a suppressed script function

class InScript {
    fun member()
        = 5
}

/**
 * TODO: doc of a script function
 */
fun documented() = 6
