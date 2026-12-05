package c15

fun doSomething(action: () -> Unit) {
    action()
}

fun main() {
    val map = mutableMapOf<Int, String>()
    doSomething { map.put(123, "abc") }
}
