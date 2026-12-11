// Named arguments beside positional ones and a trailing lambda: a trailing lambda binds to the
// last parameter whatever was named before it, and a positional argument after a named one in
// its own position keeps its position.

fun pair(a: Int, b: Int = 10, c: Int = 100): Int = a * 10000 + b * 100 + c

fun main() {
    val words = listOf("HTML", "Tag", "Parser")
    println(words.joinToString(separator = "") { it.lowercase() })
    println(words.joinToString(separator = "-", prefix = "<") { it.length.toString() })
    println(words.joinToString(prefix = "(", postfix = ")") { it.take(1) })
    println(words.joinToString(separator = "") { word -> if (word.length > 3) word.lowercase() else word })
    println(words.joinToString(""))
    println(pair(a = 1, 2))
    println(pair(a = 3, b = 4, 5))
    println(pair(1, c = 7))
}
