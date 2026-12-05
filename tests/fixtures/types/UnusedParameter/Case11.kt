package c11

class Test {
    val value = usedMethod(1, 2)

    private fun usedMethod(unusedParameter: Int, usedParameter: Int) {
        println(usedParameter)
    }
}
