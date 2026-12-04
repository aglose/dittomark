package c46

class Tiles(val step: Int) {
    private fun key(step: Int, x: Int): Long = step.toLong() + x

    // `step` is read in other functions and through receivers, not here.
    private inline fun covering(step: Int, width: Float, each: (Int) -> Unit) {
        each(width.toInt())
    }

    fun draw(other: Tiles) {
        with(other) { println(step) }
        covering(step, 1f) { println(key(it, it)) }
    }
}
