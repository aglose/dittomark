package own01

fun doubles() {
    val x = 1.0 + 2.0
        - 3.0
    println(x)
}

fun longs() {
    val x = 1L + 2L
        - 3L
    println(x)
}

fun variable(y: Int) {
    val x = 1 + 2
        - y
    println(x)
}

fun parenthesized() {
    val x = 1 + 2
        - (3)
    println(x)
}

fun hex() {
    val x = 1 + 2
        + 0x10
    println(x)
}

fun lastInLambda(): Int {
    val f = {
        val a = 1
        -1
    }
    return f()
}

fun lastInBlockBody() {
    println(1)
    - 2
}

fun lastInUnitLambda() {
    listOf(1).forEach {
        println(it)
        -1
    }
}

fun inLoop() {
    for (i in 0..1) {
        println(i)
        - 1
    }
}

fun times() {
    val x = 1
        - 2 * 3
    println(x)
}

fun withComment() {
    val x = 1
        // a comment
        - 2
    println(x)
}

fun sameLine() {
    val x = 1; - 2
    println(x)
}

val property = run {
    val x = 1
    - 2
}

class Init {
    init {
        println(1)
        - 2
    }
}
