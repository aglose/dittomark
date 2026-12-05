package c24

fun <T : Any> listOfNotNull(vararg elements: T?): List<T> = TODO()

val strings = listOfNotNull("string", null)
