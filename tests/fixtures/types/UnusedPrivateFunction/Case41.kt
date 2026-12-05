package c41

class Test {
    val value = 1.f()

    private fun f(): Int {
        return 5
    }

    private fun Int.f(): Int {
        return this
    }

    private fun String.f(): Int {
        return toInt()
    }
}
