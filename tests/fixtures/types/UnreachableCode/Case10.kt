package c10

enum class E { A, B }

fun test(e: E): Int {
    when (e) {
        E.A -> return 1
        E.B -> return 2
    }
    return 0
}
