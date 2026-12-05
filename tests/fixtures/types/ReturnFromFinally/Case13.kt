package c13

val property: String = "property"
val expression = try {
    "try"
} catch (e: Exception) {
    "exception"
} finally {
    println("finally")
    property
}
