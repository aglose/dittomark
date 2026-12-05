package c19

class C {
    fun has() = true
}

fun f() {
    C().apply {
        if (has()) {
            // actions
        }
    }
}
