package c7

fun test(list: List<Int>): List<String> {
    return listOf("a", "b", "c").map outer@{ s ->
        list.map {
            if (it == 1) return@outer "-"
            it
        }.joinToString("") + s
    }
}
