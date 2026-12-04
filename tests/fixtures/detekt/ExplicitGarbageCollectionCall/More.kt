package cases.more

enum class G1(x: Unit) { A(System.gc()), B(run { System.gc() }) }
class G2 : B by foo(System.gc())
class G3 { constructor() : this(System.gc()); constructor(x: Unit) }
@Ann([System.gc()]) class G4
fun g5() {
    x = System.gc()
    System.gc()!!
    return System.gc()
    (System.gc())
    foo.bar[System.gc()]
    foo().System.gc()
    a.System.gc()
    Runtime.getRuntime().gc().toString()
    Foo(System.gc())
    Foo<Int>(System.gc())
    this.System.gc()
    System.gc() as Unit
    System.gc() is Unit
    -System.gc()
    System.gc()::class
    throw System.gc()
    l@ System.gc()
    @Ann System.gc()
    System.gc() + foo(System.gc())
    foo() + System.gc()
    foo { } ?: System.gc()
    val o = object { val x = System.gc(); fun f() { System.gc() } }
    val l = fun() { System.gc() }
    fun local() = System.gc()
    for (i in System.gc()) System.gc()
    when (System.gc()) { System.gc() -> System.gc() }
    try { System.gc() } catch (e: Exception) { System.gc() } finally { System.gc() }
    System::gc
    System.gc()?.let { }
    System?.runFinalization()
    Runtime.getRuntime()?.gc()
    Runtime?.getRuntime().gc()
    Runtime.getRuntime() .gc()
    Runtime.getRuntime(1).gc()
    Runtime.getRuntime().
        gc()
    Runtime
        .getRuntime()
        .gc()
    Runtime.getRuntime()
        .gc()
    System
        .gc()
}
class G6(val x: Unit = System.gc()) { init { System.gc() } ; val y by lazy { System.gc() } ; val z: Unit get() = System.gc() }
fun g7(x: Unit = System.gc()) = System.gc()
