package cases

/** Doc of the first. */
class First

fun between() {}

/** Doc of the second: the finding is at its name. */
@Deprecated("x")
internal data class Second(val x: Int)

object Third
typealias NotCounted = Int
