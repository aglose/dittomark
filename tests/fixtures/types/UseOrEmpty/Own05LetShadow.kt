package o5

fun <T> T.let(block: (T) -> String): String = block(this)

fun shadowed(x: Int?) = x?.let { "a$it" } ?: ""
fun other(x: Int?, y: List<Int>?) = y?.let { x } ?: emptyList<Int>()
