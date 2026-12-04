package app.pkg

import android.app.Activity
import android.view.View
import android.widget.TextView

class Main : Activity() {
    lateinit var m1: View
    lateinit var m2: View
    var arr = arrayOfNulls<View>(2)

    fun basic() {
        val a = findViewById<View>(R.id.a)
        val b = findViewById<View>(R.id.a)
        val c = findViewById<View>(R.id.b)
    }

    fun sameLhs() {
        var a: View
        a = findViewById(R.id.a)
        a = findViewById(R.id.a)
    }

    fun members() {
        m1 = findViewById(R.id.a)
        m2 = findViewById(R.id.a)
        this.m1 = findViewById(R.id.b)
        this.m2 = findViewById(R.id.b)
    }

    fun arrays() {
        arr[0] = findViewById(R.id.a)
        arr[1] = findViewById(R.id.a)
    }

    fun receivers(v1: View, v2: View) {
        val a = v1.findViewById<View>(R.id.a)
        val b = v2.findViewById<View>(R.id.a)
        val c = v1.findViewById<View>(R.id.a)
    }

    fun branches(x: Boolean) {
        if (x) {
            val a = findViewById<View>(R.id.a)
        } else {
            val b = findViewById<View>(R.id.a)
        }
        val c = findViewById<View>(R.id.a)
    }

    fun comparison() {
        if (findViewById<View>(R.id.a) == null) return
        val a = findViewById<View>(R.id.a)
        val b = findViewById<View>(R.id.a)
    }

    fun casts() {
        val a = findViewById<View>(R.id.a) as TextView
        val b = (findViewById<View>(R.id.a)) as TextView
        val c = findViewById<View>(R.id.a) as? TextView
    }

    fun chained() {
        val a = findViewById<View>(R.id.a).rootView
        val b = findViewById<View>(R.id.a).rootView.rootView
    }

    fun nested() {
        val a = listOf(findViewById<View>(R.id.a))
        val b = findViewById<View>(R.id.a)
        val c = findViewById<View>(R.id.a)
    }

    fun requireIt() {
        val a = requireViewById<View>(R.id.a)
        val b = findViewById<View>(R.id.a)
    }

    fun frameworkR() {
        val a = findViewById<View>(android.R.id.content)
        val b = findViewById<View>(android.R.id.content)
        val c = findViewById<View>(app.pkg.R.id.c)
        val d = findViewById<View>(R.id.c)
    }

    fun earlyReturn(x: Boolean) {
        val a = findViewById<View>(R.id.a)
        if (x) return
        val b = findViewById<View>(R.id.a)
    }

    fun plainReturn(x: Boolean) {
        val a = findViewById<View>(R.id.a)
        return
        val b = findViewById<View>(R.id.a)
    }

    fun loops(xs: List<Int>) {
        for (x in xs) {
            val a = findViewById<View>(R.id.a)
            val b = findViewById<View>(R.id.a)
        }
        for (x in xs) {
            val a = findViewById<View>(R.id.b)
        }
        val c = findViewById<View>(R.id.b)
    }

    fun lambdas() {
        run {
            val a = findViewById<View>(R.id.a)
        }
        val b = findViewById<View>(R.id.a)
        listOf(1).forEach {
            val c = findViewById<View>(R.id.b)
            println(c)
        }
        val d = findViewById<View>(R.id.b)
    }

    fun notAssigned() {
        findViewById<View>(R.id.a).visibility = View.GONE
        findViewById<View>(R.id.a).visibility = View.GONE
    }

    fun layoutId() {
        val a = findViewById<View>(R.layout.a)
        val b = findViewById<View>(R.layout.a)
    }

    fun whenBranches(x: Int) {
        when (x) {
            1 -> { val a = findViewById<View>(R.id.a) }
            2 -> { val b = findViewById<View>(R.id.a) }
        }
        val c = findViewById<View>(R.id.a)
    }
}
