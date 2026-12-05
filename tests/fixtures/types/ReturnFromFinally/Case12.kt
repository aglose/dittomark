package c12

val expression = try {
    "try"
} catch (e: Exception) {
    "exception"
} finally {
    println("finally")
}
