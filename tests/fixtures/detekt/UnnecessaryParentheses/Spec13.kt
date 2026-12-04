class Clazz {
    fun test(first: (Int) -> Unit, second: (Int) -> Unit) {
        first(1)
        second(2)
    }

    fun call() {
        test({ println(it) }, { println(it) })
    }
}
