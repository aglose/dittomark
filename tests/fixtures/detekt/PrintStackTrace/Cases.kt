package cases

fun x1() {
    try {
    } catch (e: Exception) {
        e.printStackTrace()
    }
}

fun x2() {
    run {
        try {
            check(false)
        } catch (e: IllegalStateException) {
            e.printStackTrace()
        }
    }
}

fun x3() {
    try {
    } catch (e: Exception) {
        e.fillInStackTrace()
        val msg = e.message
        fun printStackTrace() {}
        printStackTrace()
    }
}

fun x4() {
    Thread.dumpStack()

    fun dumpStack() {}
    dumpStack()
}

fun threads(other: Any) {
    Thread?.dumpStack()
    java.lang.Thread.dumpStack()
    Thread .dumpStack()
    Thread.
        dumpStack()
    Thread.dumpStack(1)
    Thread.dumpStack { }
    Thread.dumpStack
    Thread.dumpStack().toString()
    Thread.currentThread().dumpStack()
    (Thread).dumpStack()
    other.dumpStack()
    Thread.dumpStack<Int>()
    Thread.`dumpStack`()
    `Thread`.dumpStack()
    Thread.dumpStackTrace()
    val f = Thread.dumpStack()
    println(Thread.dumpStack())
    Thread.dumpStack()()
    Thread/* c */.dumpStack()
}

fun catches(other: Exception, a: Array<Int>) {
    try {
    } catch (e: Exception) {
        e?.printStackTrace()
        e .printStackTrace()
        e. printStackTrace()
        e
            .printStackTrace()
        e.printStackTrace(System.err)
        e.printStackTrace ()
        e.printStackTrace
        e.printStackTrace { }
        e.printStackTrace<Int>()
        e.printStackTrace().toString()
        e.printStackTrace()()
        e.cause.printStackTrace()
        e.cause?.printStackTrace()
        other.printStackTrace()
        (e).printStackTrace()
        e!!.printStackTrace()
        e.printStackTraceX()
        e/* c */.printStackTrace()
        println(e.printStackTrace())
        val x = e.printStackTrace()
        listOf(1).forEach { e.printStackTrace() }
        if (true) e.printStackTrace() else e?.printStackTrace()
        // Neighbours with one element between them are reported too.
        e+printStackTrace()
        e + printStackTrace()
        e==printStackTrace()
        e?:printStackTrace()
        other+printStackTrace()
        e;printStackTrace()
        e; printStackTrace()
        other;printStackTrace()
        e
        printStackTrace()
        e

        printStackTrace(1)
        e // comment
        printStackTrace()
        a[e,printStackTrace()]
        a[e, printStackTrace()]
        a[other,printStackTrace()]
        foo(e,printStackTrace())
        val l = { e
            printStackTrace() }
    }
}

fun operators(a: Array<Int>, x: Any) {
    try {
    } catch (e: Exception) {
        e=printStackTrace()
        e+=printStackTrace()
        e..printStackTrace()
        e!=printStackTrace()
        e&&printStackTrace()
        e*printStackTrace()
        e-printStackTrace()
        e to printStackTrace()
        e in printStackTrace()
        e.x.printStackTrace()
        x.e.printStackTrace()
        x.e
        printStackTrace()
        e::printStackTrace
        when (e) { else -> printStackTrace() }
        val s = "$e.printStackTrace()"
        val t = "${e}.printStackTrace()"
        val u = "${e.printStackTrace()}"
        @Anno e.printStackTrace()
        label@ e.printStackTrace()
        val l = listOf(e,printStackTrace())
        val c = @Anno([e,printStackTrace()]) 1
        val f = fun() { e.printStackTrace() }
        val o = object { fun g() = e.printStackTrace() }
        return e.printStackTrace()
    }
}

fun backticks() {
    try {
    } catch (`e`: Exception) {
        e.printStackTrace()
        `e`.printStackTrace()
    }
    try {
    } catch (ex: Exception) {
        `ex`.printStackTrace()
    }
}

fun nested() {
    try {
    } catch (e: Exception) {
        try {
        } catch (e: IllegalStateException) {
            e.printStackTrace()
        }
        try {
        } catch (inner: IllegalStateException) {
            e.printStackTrace()
            inner.printStackTrace()
        } finally {
            e.printStackTrace()
        }
    }
    try {
        val e = Exception()
        e.printStackTrace()
    } catch (e: Exception) {
    } finally {
        e.printStackTrace()
    }
    try {
    } catch (e: Exception) {
        try {
        } catch (e: Exception) {
            try {
            } catch (e: Exception) {
                e.printStackTrace()
            }
        }
    }
}

fun notInCatch(e: Exception) {
    e.printStackTrace()
    try {
        e.printStackTrace()
    } finally {
        e.printStackTrace()
    }
}

@Suppress("PrintStackTrace")
fun suppressed() {
    Thread.dumpStack()
    try {
    } catch (e: Exception) {
        e.printStackTrace()
    }
}
