package p.local

fun a() {
    val before: Void? = null
    class Void
    val after: Void? = null
}

fun b() {
    val clean: Void? = null
    run {
        class Void
        val inner: Void? = null
    }
    val outer: Void? = null
}

class C {
    init {
        class Void
        val x: Void? = null
    }
    fun f(v: Void?) {}
}

fun d() {
    class Local {
        class Void
        fun f(v: Void?) {}
        inner class Deeper {
            val z: Void? = null
        }
    }
}

fun e() {
    val o = object {
        inner class Void
        fun f(v: Void?) {}
    }
}

fun f() {
    class Void {
        fun self(): Void? = null
    }
}
