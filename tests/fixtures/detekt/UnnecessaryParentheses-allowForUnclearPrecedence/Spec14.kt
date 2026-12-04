class Clazz {
    fun test(text: String, first: () -> Unit, second: () -> Unit) {
        first()
        second()
    }

    fun call() {
        test("hello", { println(it) }) { println(it) }
    }
}
