// CRLF line ends: quoted text has no `\r`.
package adversarial

fun crlf(a: Int, l: List<String>) {
    a.takeUnless {
        it.isNot(
            1
        ) && it.isNotEmpty(
        ) && !(
            it > 0
        )
    }
    l.none { s ->
        s != (
            "x"
        )
    }
}

fun Int.isNot(x: Int) = this != x
fun Int.isNotEmpty() = this != 0
