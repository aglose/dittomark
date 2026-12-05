package c39

fun test() {
    object {
        val a: Int = 0
        init {
            listOf<Int>().map { a ->
                // this access
            }
        }
    }
}
