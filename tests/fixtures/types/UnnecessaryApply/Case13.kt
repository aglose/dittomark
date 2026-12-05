package c13

class C {
    var prop = 0
}

fun main() {
    val c = C().apply {
        prop = 1
    }
}
