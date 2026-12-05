package c17

fun f() {
    val lambda = { item: Int, that: String ->
        println(item)
        item.toString() + that
    }
}
