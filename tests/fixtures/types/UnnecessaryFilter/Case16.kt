package c16

fun <T> Sequence<T>.count() : Any{
    return Any()
}

val x = listOf<Int>().asSequence().count()
val y = listOf<Int>().asSequence().filter { it > 0 }.count()
