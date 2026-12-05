package c26

typealias Predicate = (Any) -> Boolean
typealias Block = (Any) -> Unit

fun main() {
    val dependencies = listOf<Pair<Predicate, Block>>(
        { it: Any -> it is String } to { it: Any -> println(it) }
    )
    dependencies.forEach { (predicate, block) ->
        if (predicate("test")) {
            block("result")
        }
    }
}
