package test.pkg

fun lambdas(items: List<Int>) {
    items.map { -> it + 1 }
    items.fold(0) {
            acc, x ->
        acc + x
    }
    items.forEach { println(it)
        println(it + 1) }
}
