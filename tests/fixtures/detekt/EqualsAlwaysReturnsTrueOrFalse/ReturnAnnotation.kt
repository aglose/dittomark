package p

class R1 {
    override fun equals(other: Any?): Boolean {
        return @Ann("x") true
    }
}

class R2 {
    override fun equals(other: Any?): Boolean {
        return @Ann true
    }
}

class R3 {
    override fun equals(other: Any?): Boolean {
        return @Ann
        true
    }
}

fun f(xs: List<Int>): Int {
    for (x in xs) { return @Ann(1) x ?: break }
    for (x in xs) { return @Ann x }
    for (x in xs) { return@f x }
    var i = 0
    return @Suppress("x") i++
}
