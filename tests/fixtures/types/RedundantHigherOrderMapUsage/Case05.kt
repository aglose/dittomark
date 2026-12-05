package c5

fun test(list: List<Int>) {
    list.map {
        if (it == 1) return@map it
        if (it == 2) return@map it
        it
    }
}
