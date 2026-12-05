package cases

fun a(): Int {
    return 1
}

fun b(): Int { return 1 }

fun c() {
    return
}

fun d(): Int {
    // comment
    return 1
}

fun e(): Int {
    return if (true) {
        return 2
    } else {
        3
    }
}

fun f() {
    throw IllegalStateException()
}

fun g(): Nothing {
    throw IllegalStateException()
}

fun h(): Int {
    return@h 1
}

class K {
    fun i(): String {
        return "x"
    }

    val p: Int
        get() {
            return 1
        }
}

fun j(): Int {
    val x = 1
    return x
}

fun k() = run {
    return 1
}

fun l(): Int {
    return 1 // trailing
}

fun m(): Int { /* c */ return 1 }

fun n(): Int {
    return 1;
}
