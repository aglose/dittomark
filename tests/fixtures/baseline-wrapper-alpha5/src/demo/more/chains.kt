package demo.more

import kotlin.math.max
import kotlin.math.max
import kotlin.math.min
import kotlin.collections.List

/**
 * Dangling at the top.
 */

class Chains {

    val a: String? = null

    fun safe(): Int? = a?.trim().also { println(it) }?.length?.plus(1)?.let { it + 1 }

    fun plain(): Int = a!!.trim()
        ?.length!!.plus(1).minus(2)

    fun longLine(): String = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa" + a // trailing comment
    fun longLine2(): List<Int> = listOf(1111111111, 2222222222, 3333333333, 4444444444, 5555555555, 6666666666, 77777777)

    fun lambdas() {
        val f = { x: Int ->
            x + 1 }
        listOf(1).map { y -> y }.filter {
            it > 0 }
        f(max(1, 2))
    }

    fun kdocInside() {
        /** Not allowed here. */
        println("x")
    }
}

class Empty {

    fun x() = Unit
}
