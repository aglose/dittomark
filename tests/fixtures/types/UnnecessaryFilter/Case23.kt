package c23

fun foo() {
    val strings = listOf("abc", "cde", "ader")
    val filteredStrings = strings.filter { "a" in it }
    filteredStrings.forEach { println(it) }
    if (filteredStrings.size > 2) {
        println("more than two")
    }
}
