package c2

fun doSomething() {}

fun test() {
    listOf(1, 2, 3)
        .map {
            doSomething()
            it
        }
        .filter { it > 1 }
}
