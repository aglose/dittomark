package adv.od

/**
 * @param `x` the x
 * @param y the y
 */
fun bt(`x`: Int, y: Int) = x + y

/**
 * @param x the x
 */
fun bt2(`x`: Int) = x

/**
 * @param `my param` spaced
 */
fun bt3(`my param`: Int) = 1

/** Doc */
class `My Class`

fun `my fun`() = 1

val `my prop` = 1

/** Doc */
private fun `private fun`() = 1

/** Doc */
private val `private prop` = 1

/**
 * @param z the z
 */
val anon = /** @param q */ fun(p: Int) = p

val anon2 = fun(p: Int) = p

/**
 * Class.
 * @param a a
 * @property b b
 */
class K(a: Int, val b: Int) {
    /**
     * @param c c
     * @param d d
     */
    constructor(c: Int) : this(c, c)

    @Ann /** @param e wrong */ constructor(e: String) : this(1, 1)
}

/**
 * @param T the type
 * @param v value
 */
class G<T>(v: T)

enum class E(val v: Int) {
    /**
     * @param v the v
     * @property w w
     */
    A(1),
    /** @param x x */
    B(2) {
        /** @param y y */
        fun g(z: Int) = z
    };

    /**
     * @param x x
     */
    constructor(x: String) : this(1)
}

interface I {
    /**
     * @param a a
     */
    fun f(b: Int)
}

/**
 * @property p p
 */
interface J

/**
 * @param x x
 */
object O

fun outer() {
    /**
     * @param a a
     */
    fun local(b: Int) = b
    /**
     * @param a a
     */
    class Local(b: Int)
}

/**
 * @param a a
 * @param b b
 */
fun withLambdaParam(a: (Int) -> Int, b: (x: Int) -> Unit) = 1

/**
 * @param a a
 */
fun Int.ext(a: Int) = a

/**
 * @param a a
 */
context(c: Int) fun ctx(a: Int) = a

/**
 * @receiver r
 * @param a a
 * @return x
 * @throws E e
 * @see a
 */
fun tags(a: Int) = a
