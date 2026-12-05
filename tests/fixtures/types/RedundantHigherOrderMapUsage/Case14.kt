package c14

fun test(list: List<Int>) {
    list.map {
        if (it == 1) return@map 0
        it
    }
}
