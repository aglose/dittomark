package c10

class Test {
    val value = usedMethod(1, 2)

    private fun usedMethod(unusedParameter: Int, usedParameter: Int): Int {
        return usedParameter
    }
}
