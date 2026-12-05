package a

@Suppress("ktlint:standard:no-multi-spaces")
class A {
    val x  = 1
}

class B {
    @Suppress("ktlint:no-multi-spaces")
    fun f()  = 1

    @Suppress("ktlint")
    val y  = 2

    @SuppressWarnings("ktlint:standard:no-multi-spaces")
    val z  = 3

    @Suppress("ktlint:standard:no-semi")
    val w  = 4

    val v  = 5

    fun g(@Suppress("ktlint:standard:no-multi-spaces") p:  Int, q:  Int) = p + q

    fun h() {
        @Suppress("ktlint:standard:no-multi-spaces")
        val local  = 1
        val other  = 2
        println(local + other)
    }

    @Suppress("unused", "ktlint:standard:no-multi-spaces")
    val u  = 6

    @kotlin.Suppress("ktlint:standard:no-multi-spaces")
    val qualified  = 7
}

/** Doc. */
@Suppress("ktlint:standard:no-multi-spaces")
// trailing comment  inside
fun i()  = 1

val after  = 8
