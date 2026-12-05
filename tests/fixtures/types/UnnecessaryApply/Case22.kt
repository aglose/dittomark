package c22

class C {
    fun f() {}
}

fun print(block: () -> C) {
    println(block())
}

fun main() {
    print {
        println("Does nothing")
        C().apply { f() }
    }
}
