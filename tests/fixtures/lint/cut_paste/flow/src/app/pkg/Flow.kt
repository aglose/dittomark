package app.pkg

import android.app.Activity
import android.view.View

class Flow : Activity() {
    fun locals() {
        var a: View
        var b: View
        a = findViewById(R.id.a)
        b = findViewById(R.id.a)
        var c: View? = null
        c = findViewById(R.id.b)
        a = findViewById(R.id.b)
    }

    fun interleave() {
        val a = findViewById<View>(R.id.a)
        val o = object : Runnable {
            override fun run() {
                val x = findViewById<View>(R.id.b)
                val y = findViewById<View>(R.id.b)
            }
        }
        val b = findViewById<View>(R.id.a)
        val c = findViewById<View>(R.id.a)
    }

    val prop: View
        get() {
            val a = findViewById<View>(R.id.a)
            val b = findViewById<View>(R.id.a)
            return b
        }


    fun tryCatch() {
        try {
            val a = findViewById<View>(R.id.a)
        } catch (e: Exception) {
            val b = findViewById<View>(R.id.a)
        } finally {
            val c = findViewById<View>(R.id.a)
        }
        val d = findViewById<View>(R.id.a)
    }

    fun whiles(x: Boolean) {
        while (x) {
            val a = findViewById<View>(R.id.a)
            break
            val b = findViewById<View>(R.id.a)
        }
        val c = findViewById<View>(R.id.a)
    }

    fun doWhiles(x: Boolean) {
        do {
            val a = findViewById<View>(R.id.a)
            if (x) break
            val b = findViewById<View>(R.id.a)
        } while (x)
        val c = findViewById<View>(R.id.a)
    }

    fun continues(xs: List<Int>) {
        for (x in xs) {
            val a = findViewById<View>(R.id.a)
            continue
        }
        val c = findViewById<View>(R.id.a)
    }

    fun continueInside(xs: List<Int>) {
        for (x in xs) {
            val a = findViewById<View>(R.id.a)
            if (x > 1) {
                continue
            }
            val b = findViewById<View>(R.id.a)
        }
    }

    fun labeled(xs: List<Int>) {
        outer@ for (x in xs) {
            for (y in xs) {
                val a = findViewById<View>(R.id.a)
                break@outer
            }
            val b = findViewById<View>(R.id.a)
        }
        val c = findViewById<View>(R.id.a)
    }

    fun labeledContinue(xs: List<Int>) {
        outer@ for (x in xs) {
            val b = findViewById<View>(R.id.b)
            for (y in xs) {
                val a = findViewById<View>(R.id.a)
                continue@outer
            }
            val c = findViewById<View>(R.id.a)
        }
    }

    fun whenBreak(xs: List<Int>) {
        for (x in xs) {
            when (x) {
                1 -> {
                    val a = findViewById<View>(R.id.a)
                    break
                }
            }
            val b = findViewById<View>(R.id.a)
        }
        val c = findViewById<View>(R.id.a)
    }

    fun whenSubject(x: Int) {
        when (val y = findViewById<View>(R.id.a)) {
            null -> {}
            else -> {
                val b = findViewById<View>(R.id.a)
            }
        }
    }

    fun whenNoSubject(x: Int) {
        when {
            x > 1 -> {
                val a = findViewById<View>(R.id.a)
                return
            }
            else -> {
                val b = findViewById<View>(R.id.a)
            }
        }
        val c = findViewById<View>(R.id.a)
    }

    fun throws() {
        val a = findViewById<View>(R.id.a)
        if (a == null) throw IllegalStateException()
        val b = findViewById<View>(R.id.a)
        throw IllegalStateException()
        val c = findViewById<View>(R.id.a)
    }

    fun elvis() {
        val a = findViewById<View>(R.id.a) ?: return
        val b = findViewById<View>(R.id.a) ?: return
        findViewById<View>(R.id.b) ?: return
        findViewById<View>(R.id.b) ?: return
        val c = findViewById<View>(R.id.c).rootView ?: return
        val d = findViewById<View>(R.id.c).rootView ?: return
    }

    fun elvisRight() {
        val a = null ?: findViewById<View>(R.id.a)
        val b = null ?: findViewById<View>(R.id.a)
    }

    fun safe(v: View?) {
        val a = v?.findViewById<View>(R.id.a)
        val b = v?.findViewById<View>(R.id.a)
    }

    fun exprIf(x: Boolean) {
        val a = if (x) findViewById<View>(R.id.a) else null
        val b = if (x) findViewById<View>(R.id.a) else null
    }

    fun texts() {
        val a = findViewById<View>(R . id . a)
        val b = findViewById<View>(R.id.a)
        val c = findViewById<View>( R.id./* x */a)
        val d = this.findViewById<View>(R.id.a)
        val e = this.findViewById<View>(R . id . a)
        val f = this . findViewById<View>(R.id.a)
    }

    fun typeChecks() {
        val a = findViewById<View>(R.id.a) is View
        val b = findViewById<View>(R.id.a) is View
    }

    fun infix() {
        val a = findViewById<View>(R.id.a) to 1
        val b = findViewById<View>(R.id.a)
        val c = findViewById<View>(R.id.a)
    }

    fun parenthesized() {
        val a = findViewById<View>((R.id.a))
        val b = findViewById<View>((R.id.a))
        val c = findViewById<View>(id = R.id.b)
        val d = findViewById<View>(id = R.id.b)
    }

    fun lambdasQuiet(x: Boolean) {
        run {
            val a = findViewById<View>(R.id.a)
            println()
        }
        val b = findViewById<View>(R.id.a)
        val c = findViewById<View>(R.id.a)
    }

    fun lambdasQuiet2() {
        apply {
            val a = findViewById<View>(R.id.a)
        }
        val b = findViewById<View>(R.id.a)
        let {
            val c = findViewById<View>(R.id.b)
            val d = findViewById<View>(R.id.b)
        }
    }

    fun otherNames() {
        val a = findViewById<View>(R.id.a)
        val b = findViewByIdx(R.id.a)
        val c = findViewById<View>(R.layout.a)
    }

    fun findViewByIdx(id: Int): View? = null
}

class WithInit : Activity() {
    init {
        val a = findViewById<View>(R.id.a)
        val b = findViewById<View>(R.id.a)
    }
}

class WithCtor : Activity {
    constructor() : super() {
        val a = findViewById<View>(R.id.c)
        val b = findViewById<View>(R.id.c)
    }
}
