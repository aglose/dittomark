package c9

class Test {
    val value = usedMethod(1)

    private fun usedMethod(used: Int) {
        println(used)
    }
}
