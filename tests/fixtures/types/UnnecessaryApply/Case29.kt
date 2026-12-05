package c29

class C {
    var p = 0
    fun f() {}
    init { C().apply { p = 1 } }
    val q: Int get() { C().apply { p = 2 }; return 1 }
    val r = C().apply { p = 3 }
    fun m(): C = C().apply { p = 4 }
    fun n(): C { C().apply { p = 5 }; return this }
    fun o(): Int { C().apply { p = 6 }
        return 1 }
    fun u() { C().apply { p = 7 } }
    fun w() = { C().apply { p = 8 } }
    constructor(i: Int) : this() { C().apply { p = 9 } }
    constructor() { C().apply { p = 10 } }
    fun z() {
        fun local() { C().apply { p = 11 } }
        local()
        val l = fun() { C().apply { p = 12 } }
    }
}
