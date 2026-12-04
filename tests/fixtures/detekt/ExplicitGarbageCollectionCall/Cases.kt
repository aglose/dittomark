package cases

fun f() {
    System.gc()
    Runtime.getRuntime().gc()
    System.runFinalization()
}

fun quirks() {
    Runtime.getRuntime().runFinalization()
    System?.gc()
    java.lang.System.gc()
    System .gc()
    System. gc()
    System.
        gc()
    Runtime.getRuntime ().gc()
    Runtime .getRuntime().gc()
    (System).gc()
    gc()
    System.`gc`()
    `System`.gc()
    System.gc
    System.gc(1)
    System.gc { }
    System.gc<Int>()
    System.gc().toString()
    System.gc().also { }
    val x = System.gc()
    Other.gc()
    System.other()
    System.gc()()

    // not visited: the rule does not descend into a call
    run { System.gc() }
    foo(System.gc())
    foo(1).bar { Runtime.getRuntime().gc() }
    listOf(1).forEach { System.runFinalization() }
    System.gc().let { System.gc() }
    foo[System.gc()]
    val l = { System.gc() }
    val o = object : Runnable {
        override fun run() {
            System.gc()
        }
    }
    if (System.gc() == Unit) System.gc() else System.runFinalization()
    System.gc() ?: System.gc()
    "${System.gc()}"
    synchronized(this) {
        System.gc()
    }
}

class Sup : Base(System.gc()) {
    @Ann(System.gc())
    val a = System.gc()
    constructor() : super(System.gc())
}

@Suppress("ExplicitGarbageCollectionCall")
fun suppressed() {
    System.gc()
}

val top = System /* c */ .gc()
val top2 = System.gc() + Runtime.getRuntime().gc()
