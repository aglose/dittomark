package c25

fun main() {
    val pairs = listOf(1 to "one", 2 to "two")
    pairs.forEach { (number, text) ->
        println(number)
    }
}
