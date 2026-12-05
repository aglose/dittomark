package c12

class C {
    var prop = 0
}

fun main() {
    val c = C()
    c.apply {
        prop = 1
    }
}
