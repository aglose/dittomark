package demo

/**
 * A doc comment that belongs to nothing.
 */

/** Bound to the class, after another doc comment. */
class Wrapped(val first: Int, val second: Int) {

    val total = first +
        second

    /** A doc comment inside the body that belongs to nothing. */

    /** Bound to the function. */
    fun compare(other: Wrapped): Boolean { return first == other.first && second == other.second && total == other.total && first + second == other.first + other.second }

    val text: String = if (first > second) { "first" } else { "second" }

    object Inner {

        fun  twoSpaces() = listOf(1,
            2)
    }
}

fun topLevel(a: Int, b: Int): Int { return a +
    b }
