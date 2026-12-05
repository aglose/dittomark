package c53

fun handlePutResultFromLambda(result: () -> String?) {
    println("Result = ${result()}")
}

fun handlePutResultDirectly(result: String?) {
    println("Result = $result")
}

fun main() {
    val map = mutableMapOf<Int, String>()
    handlePutResultFromLambda { map.put(123, "abc") }
    handlePutResultDirectly(map.put(123, "abc"))
}
