package own01

fun outer(xs: List<Int>, block: () -> Unit) {
    xs.forEach {
        block()
        run { println(it) }
    }
    xs.forEach {
        println()
        xs.map { it + 1 }
    }
    xs.forEach {
        val f = fun(it: Int) = it
        f(1)
    }
    run {
        println()
        val it = 3
        it.toString()
    }
    xs.forEach { _ ->
        println()
        println()
    }
    xs.forEach label@{
        if (it > 3) return@label
        println()
    }
    xs.forEach {
        "$it"
        println()
    }
    xs.forEach { println(
        it) }
}

class It(val it: Int)

fun g(xs: List<It>) {
    xs.forEach {
        println()
        It(3).it
    }
}
