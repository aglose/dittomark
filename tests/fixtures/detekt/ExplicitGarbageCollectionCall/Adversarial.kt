package p

class C(val x: Any = System.gc()) {
    val a = System.gc()
    val b by lazy { System.gc() }
    val c: Unit get() = System.gc()
    init { System.gc() }
    constructor() : this(System.gc())
    fun f() = Runtime.getRuntime().gc()
    fun g() {
        System?.gc()
        System.runFinalization()
        Runtime.getRuntime()?.runFinalization()
        System.gc<Int>()
        System.gc { }
        System.gc(1)
        System.`gc`()
        System.gc().let { }
        (System.gc())
        x[System.gc()]
        if (System.gc() == Unit) {}
        val l = { System.gc() }
        val o = object { fun h() = System.gc() }
        foo(System.gc())
        foo { System.gc() }
        foo()[System.gc()]
        java.lang.System.gc()
        Runtime.getRuntime( ).gc()
        System.gc()()
        System.gc()!!
        System::gc
        System.gc()?.let { }
        a.System.gc()
        System. gc()
        System
            .gc()
        System /* c */ .gc()
    }
}

@Ann(System.gc())
class D : Base(System.gc())

enum class E(val u: Unit) {
    X(System.gc()),
    Y(foo(System.gc()))
}

fun h(a: Unit = System.gc()) = 1 + System.gc()

val q = """${System.gc()}"""

fun r() = foo(1).bar { System.gc() }.baz(System.gc())
fun s() = foo(1)
    .also { }
    .let { System.gc() }
