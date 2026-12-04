package cases

fun shapes(xs: List<Int>) {
    xs.map { it, -> it }
    xs.map { /* c */ it -> it }
    xs.map {
        // c
        it -> it
    }
    xs.map { it /* c */ -> it }
    xs.forEach l@{ it: Int -> return@l }
    xs.map({ it -> it })
    xs.map() { it -> it }
    val f: (Int) -> Int = l1@ l2@ { it -> it }
    val g = @Suppress("x") @Suppress("y") { it: Int -> it }
}

class InClass {
    val p = { it: Int -> it }
    val q: (Int) -> Int get() = { it -> it }
    init {
        listOf(1).map { it -> it }
    }
    fun default(a: (Int) -> Int = { it -> it }) = a
    companion object {
        val r = listOf(1).map { it -> it }
    }
}

enum class E(val f: (Int) -> Int) {
    A({ it -> it }),
    B({ it: Int -> it }) {
        val s = listOf(1).map { it -> it }
    },
}

val inString = "${listOf(1).map { it -> it }}"
val nested = listOf(listOf(1)).map { it -> it.map { it -> it } }
val destructuringIt = listOf(1 to 2).map { (`it`) -> it }
val typedNullable = { it: Int? -> it }
val functionType = { it: (Int) -> Int -> it(1) }
val suspendIt = suspend { it: Int -> it }
val many = { a: Int, it: Int, b: Int -> a + it + b }
val manyTrailing = { a: Int, it: Int, -> a + it }
val withDestructuring = listOf((1 to 2) to 3).map { (a, b), it -> a }
val twoIts = { it: Int, `it`: Int -> 1 }
val itAndUnderscore = { it: Int, _: Int -> it }
