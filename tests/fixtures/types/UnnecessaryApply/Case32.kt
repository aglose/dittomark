package c32

class C {
    var p = 0
    val list = mutableListOf(1)
    var next: C? = null
    fun f() {}
}

fun test(c: C) {
    c.apply { list.add(1) }
    c.apply { list }
    c.apply { next?.p }
    c.apply { next!!.p }
    c.apply { next?.f() }
    c.apply { next = null }
    c.apply { next?.p = 1 }
    c.apply { list[0] = 1 }
    c.apply { list += 1 }
    c.apply { p++ }
    c.apply { ++p }
    c.apply { p -= 1 }
    c.apply { p *= 2 }
    c.apply { p /= 2 }
    c.apply { p %= 2 }
    println()
}
