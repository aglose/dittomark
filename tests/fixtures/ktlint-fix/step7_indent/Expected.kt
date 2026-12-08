package test.indent

/**
* Badly aligned doc comment.
 * @param a first
*/
fun <T> compute(
    a: Int,
    b: List<Int>,
): Int where T : CharSequence,
             T : Comparable<T> {
    val chained =
        b
            .filter { x ->
                x > 0
            }.map {
                it + 1
            }
    val raw1 =
        """
        line1
          line2
        """.trimIndent()
    val raw2 =
        """
      |a
      |b
        """.trimMargin()
    return chained.size + raw1.length + raw2.length
}

@Suppress("ktlint:standard:indent")
fun keepBadIndent() {
	  val untouched = 1
}
