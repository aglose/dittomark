package c26

class Mine {
    fun map(f: (Int) -> Int): List<Int> = emptyList()
}

fun List<Int>.map(x: Int, f: (Int) -> Int) = this

fun f(m: Mine, l: List<Int>) {
    m.map { it }
    l.map { it }
    l.map(1) { it }
}
