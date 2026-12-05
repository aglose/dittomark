package c4

fun x(a: Int) =
    when (a) {
        1 -> println("something")
        else -> throw IllegalStateException()
    }
