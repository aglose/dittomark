package c33

class C {
    var p = 0
    fun f() {}
}

fun test(c: C?, items: List<C>) {
    println(c?.apply { p = 1 })
    items.first().apply { p = 2 }
    items.map { it.apply { p = 3 } }
    items.forEach { it.apply { p = 4 } }
    items.forEach {
        it.apply { p = 5 }
        println()
    }
    items.forEach { it.apply { p = 6 }; Unit }
    items.firstOrNull()?.apply { p = 7 }
    println()
}
