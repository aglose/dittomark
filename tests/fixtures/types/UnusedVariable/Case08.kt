package c8

fun main() {
    val variable = "used variable"
    val consumer = Function1<String, String> { it }
    consumer.apply(variable)
}
