fun top() {
    println(1)
    println(2)
}

fun outer() {
    fun inner() {
        println(1)
        println(2)
    }
    println(3)
    println(4)
}

val anon = fun() {
    println(1)
    println(2)
}

run {
    fun inStatement() {
        println(1)
        println(2)
    }
}

class C {
    fun member() {
        println(1)
        println(2)
    }
}

/** doc */
fun documented() {
    /**
     * doc
     */
    println(1)
}
