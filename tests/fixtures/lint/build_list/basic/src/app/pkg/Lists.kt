package app.pkg

class Item(val x: Int)

fun helper(): Int = 1

fun cases(xs: List<Int>, flag: Boolean) {
    buildList { add(1) }
    buildList { listOf(1) }
    buildList { }
    buildList<Int> { addAll(xs) }
    buildList { this.add(1) }
    buildList { this@buildList.add(1) }
    buildList { xs.forEach { add(it) } }
    buildList { xs.forEach(::add) }
    buildList(10) { }
    buildList { 1 }
    kotlin.collections.buildList { }
    buildList { println("x") }
    buildList { size }
    buildList { forEach { } }
    buildList { let { } }
    buildList({ })
    buildList {
        if (flag) {
            xs.map { it + 1 }
        } else {
            emptyList<Int>()
        }
    }
    buildList { buildList { add(1) } }
    buildList { Item(helper()) }
    buildList { require(flag); check(flag); error("x") }
    buildList { repeat(3) { add(it) } }
    buildList { with(xs) { size } }
    buildList { removeAt(0) }
    buildList { xs.toMutableList().add(1) }
    buildList { requireNotNull(xs).size }
    buildList { val l = mutableListOf<Int>(); l.add(1) }
    buildList<String> { Pair(1, 2) }
    buildList { add(element = 2) }
    buildList { this += 1 }
    buildList { set(0, 1) }
}
