package c7

fun main() {
    val a = listOf(mutableListOf(""))
                .map { it.apply { add("") } }
}
