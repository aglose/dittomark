package c7

class Test {
    val value = usedMethod(1)
    val value2 = usedMethod2(1)

    private fun usedMethod(unusedParameter: Int): Int {
        return 5
    }

    private fun usedMethod2(unusedParameter: Int): Int {
        return 5
    }
}
