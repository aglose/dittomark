package cases

fun toDo() {
    throw IllegalStateException()
}

fun todo2() = throw IllegalStateException()

fun todo3() {
    throw IllegalStateException()
}

class A {
    override fun toString(): String {
        throw IllegalStateException()
    }

    override fun hashCode(): Int {
        throw IllegalStateException()
    }

    fun toDo() {
        return
    }
}
