class Bar(var value: Boolean) {
    operator fun not() = false
}

val Boolean.bar get() = Bar(false)

fun test() {
    val someBool = false
    val a = !someBool.bar
    val b = (!someBool).bar
}
