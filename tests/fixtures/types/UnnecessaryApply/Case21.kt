package c21

class C {
    fun f() {}
}

fun main() {
    val c = if (5 >= 3) {
        C().apply { f() }
    } else {
        C()
    }
}
