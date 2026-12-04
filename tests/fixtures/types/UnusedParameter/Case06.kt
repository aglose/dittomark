package c6

class Test {
    val value = usedMethod(1)

    private fun usedMethod(unusedParameter: Int): Int {
        return 5
    }
}
