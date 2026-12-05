package c8

class Test {
    val value = usedMethod(1)

    private fun usedMethod(used: Int): Int {
        return used
    }
}
