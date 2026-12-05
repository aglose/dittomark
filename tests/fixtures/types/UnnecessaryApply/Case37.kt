package c37

class C {
    var p = 0
    inner class In {
        var z = 0
        fun g(c: C) {
            c.apply { p }
            c.apply { z }
            c.apply { this@In.z = 1 }
            c.apply { this@C.p = 1 }
            In().apply { p }
            In().apply { z }
            In().apply { this@C.p = 2 }
        }
    }
}

fun f(c: C) {
    val o = object { var m = 1; fun mm() {} }
    o.apply { m }
    o.apply { mm() }
    o.apply { this }
    c.apply { object { val k = p } }
    c.apply { object : Runnable { override fun run() { p = 1 } } }
}

enum class E { A, B; var v = 0; fun e() {} }

fun g(e: E) {
    e.apply { v = 1 }
    e.apply { e() }
    e.apply { name }
    e.apply { ordinal }
    E.A.apply { v = 2 }
}

interface I { val iv: Int; fun im() }

fun h(i: I, s: String, l: List<Int>, m: Map<String, Int>) {
    i.apply { iv }
    i.apply { im() }
    s.apply { length }
    s.apply { isEmpty() }
    s.apply { trim() }
    l.apply { size }
    l.apply { first() }
    l.apply { isEmpty() }
    m.apply { keys }
    m.apply { size }
    m.apply { get("a") }
    m.apply { entries.size }
}
