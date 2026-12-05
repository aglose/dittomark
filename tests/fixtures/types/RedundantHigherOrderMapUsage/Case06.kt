package c6

fun doSomething() {}

fun test(list: List<Int>): List<Int> {
    return list.map {
        if (it == 1) return emptyList()
        doSomething()
        it
    }
}
