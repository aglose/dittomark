package c40

class Test {
    val value = f(1)

    private fun f(): Int {
        return 5
    }

    private fun f(num: Int): Int {
        return num
    }

    private fun f(num: String): Int {
        return num.toInt()
    }
}
