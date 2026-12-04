package probe

annotation class Ann

fun f() {
    // a plain comment above a local variable

    @Ann /** @deprecated after the annotation */
    val local = 1

    // right above
    @Ann /** @deprecated after the annotation */
    val local2 = 2

    val l = { a: Int,
        // plain
        @Ann /** @deprecated lambda param */ b: Int -> a + b }
}

class C(
    // plain above a parameter
    @Ann /** @deprecated parameter */ val p: Int,
) {
    // plain above a secondary constructor
    @Ann /** @param z gone */
    constructor(x: Int, y: Int) : this(x)

    // plain above the companion
    @Ann /** @deprecated companion */
    companion object
}

class D {
    /* block */ @Ann /** comp doc */
    companion object
}

// plain above, undocumented companion
class E {
    // plain
    companion object
}

class G {
    x; // trailing
    @Ann /** @deprecated after trailing */
    fun g() {}
}
