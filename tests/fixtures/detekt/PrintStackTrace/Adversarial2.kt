package adv

fun p1() {
    try {
    } catch (e: Exception) {
        run { e.printStackTrace() }
        e?.printStackTrace()
        e!!.printStackTrace()
        (e).printStackTrace()
        e.printStackTrace(System.out)
        e.printStackTrace ()
        e.printStackTrace<Int>()
        e.printStackTrace{}
        e.`printStackTrace`()
        e..printStackTrace()
        e..<printStackTrace()
        e?:printStackTrace()
        e==printStackTrace()
        e&&printStackTrace()
        e in printStackTrace()
        e
        printStackTrace()
        e

        printStackTrace()
        e	printStackTrace()
        "${e.printStackTrace()}"
        "$e.printStackTrace()"
        foo(e,printStackTrace())
        foo[e,printStackTrace()]
        listOf(e).forEach { it.printStackTrace() }
        val x = e.printStackTrace()
        e.printStackTrace().also { }
        if (true) e.printStackTrace() else e.printStackTrace()
        when (e) { is Exception -> e.printStackTrace() }
        e.printStackTrace(
        )
        e/**/.printStackTrace()
        e.
        printStackTrace()
        e
            .printStackTrace()
        e.printStackTrace();e.printStackTrace()
        `e`.printStackTrace()
        e::printStackTrace
        e.printStackTrace(  )
        e.printStackTraceX()
        e as printStackTrace()
    }
}
fun p2() {
    try {
    } catch (`e`: Exception) {
        e.printStackTrace()
        `e`.printStackTrace()
    }
    try {
    } catch (e: Exception) {
        try {
        } catch (e: Exception) {
            e.printStackTrace()
        }
        try {
        } catch (f: Exception) {
            e.printStackTrace()
            f.printStackTrace()
        }
    }
}
fun p3() {
    Thread.dumpStack()
    Thread?.dumpStack()
    Thread .dumpStack()
    Thread
        .dumpStack()
    java.lang.Thread.dumpStack()
    (Thread).dumpStack()
    Thread::dumpStack
    dumpStack()
    Thread.dumpStack<Int>()
    Thread.`dumpStack`()
    Thread.dumpStack {}
    Thread.dumpStack().foo
    dumpStack().Thread
    Thread.dumpStack()()
    run { Thread.dumpStack() }
    val x = Thread.dumpStack()
    "${Thread.dumpStack()}"
    `Thread`.dumpStack()
    Thread.dumpStack (1)
    Thread.dumpStackX()
    Thread.dumpStack()!!
}
class P4 {
    val x = Thread.dumpStack()
    init {
        try {} catch (e: Throwable) { e.printStackTrace() }
    }
    fun f() = try {} catch (e: Throwable) { e.printStackTrace() }
}
