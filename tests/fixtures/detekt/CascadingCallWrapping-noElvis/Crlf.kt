// CRLF line ends: detekt reads the file with `\n` line breaks, so quoted text has no `\r`.
package adversarial

fun crlf(a: String?, b: List<String>) {
    a!!
        .trim().map {
            it
        }
    a!!
        .trim().length.plus(
            1
        )
    a
        ?.trim()?.let {
            it
        }
    a
        .orEmpty() ?: listOf(
            1
        )
}
