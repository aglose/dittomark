package c17

class Test {
    private fun unusedFunction() {
        return someOtherUnusedFunction()
    }

    private fun someOtherUnusedFunction() {
        println("Never used")
    }
}
