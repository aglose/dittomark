package app.own

fun TODO(): Nothing = throw IllegalStateException()

class OwnTodo {
    fun f(): Int = TODO()
    fun g(): Int = TODO("std")
}
