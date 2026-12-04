package p

fun f(c: Boolean) {
    if (c) @A lateinit var a: String else @A lateinit var b: String
    if (c) lateinit var a2: String
    else lateinit var b2: String
    if (c) {} else
        @A lateinit var b3: String
    when (@A lateinit val s = c) {}
    when (/** k */ @A lateinit val s = c) {}
    for (i in 1..2) @A lateinit var q: String
    while (c) @A
    lateinit var w: String
    val l = { /* x */ lateinit var x: String }
    val l2 = {
        // y
        lateinit var y: String
    }
    try { lateinit var t: String } finally {}
    x = @A lateinit var r: String
    foo(@A lateinit var r2: String)
}

class Outer(val o: Any = object { lateinit var cp: String }) {
    companion object {
        // co
        lateinit var co: String
    }
    object Obj {
        lateinit var ob: String
    }
    val v: Any get() {
        lateinit var g: String
        return 1
    }
    fun m(p: Any = object { lateinit var dp: String }) {
        class Local {
            lateinit var lc: String
        }
    }
    init {
        /** doc */
        // plain
        lateinit var i: String
    }
}

enum class En {
    A {
        lateinit var ea: String
    }
}

/* block */ lateinit var top: String
@file:Suppress("x")
