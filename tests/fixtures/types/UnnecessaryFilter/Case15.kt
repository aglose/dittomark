package c15

fun <T> List<T>.count() : Any{
    return Any()
}

val x = listOf<Int>().count()
val y = listOf<Int>().filter { it > 0 }.count()
