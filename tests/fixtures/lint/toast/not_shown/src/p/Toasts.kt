package p

import android.content.Context
import android.widget.Toast
import android.widget.Toast as T

class Toasts(private val c: Context) {
    private var field: Toast? = null

    fun body() {
        Toast.makeText(c, "first", Toast.LENGTH_SHORT)
        android.widget.Toast.makeText(c, "qualified", Toast.LENGTH_LONG)
        T.makeText(c, "alias", T.LENGTH_LONG)
        Toast.makeText(c, "last", Toast.LENGTH_SHORT)
    }

    fun shown() {
        Toast.makeText(c, "x", Toast.LENGTH_SHORT).show()
        val t = Toast.makeText(c, "x", Toast.LENGTH_SHORT)
        t.show()
        val unused = Toast.makeText(c, "unused", Toast.LENGTH_SHORT)
    }

    fun escapes(): Toast {
        field = Toast.makeText(c, "x", Toast.LENGTH_SHORT)
        keep(Toast.makeText(c, "x", Toast.LENGTH_SHORT))
        return Toast.makeText(c, "x", Toast.LENGTH_SHORT)
    }

    fun expression() = Toast.makeText(c, "x", Toast.LENGTH_SHORT)

    fun lambdas() {
        run { Toast.makeText(c, "lambda last", Toast.LENGTH_SHORT) }
        run {
            Toast.makeText(c, "lambda first", Toast.LENGTH_SHORT)
            println()
        }
        for (i in 0..2) {
            Toast.makeText(c, "loop", Toast.LENGTH_SHORT)
        }
        while (true) {
            Toast.makeText(c, "while", Toast.LENGTH_SHORT)
        }
    }

    fun branches(b: Boolean) {
        if (b) {
            Toast.makeText(c, "branch first", Toast.LENGTH_SHORT)
            println()
        }
        try {
            Toast.makeText(c, "try first", Toast.LENGTH_SHORT)
            println()
        } catch (e: Exception) {
        }
    }

    val getter: Unit
        get() {
            Toast.makeText(c, "getter", Toast.LENGTH_SHORT)
        }

    constructor(c: Context, n: Int) : this(c) {
        Toast.makeText(c, "secondary", Toast.LENGTH_SHORT)
    }

    init {
        Toast.makeText(c, "init", Toast.LENGTH_SHORT)
    }

    val listener = Runnable { Toast.makeText(c, "property lambda", Toast.LENGTH_SHORT); println() }

    val anonymous = object : Runnable {
        override fun run() {
            Toast.makeText(c, "object method", Toast.LENGTH_SHORT)
        }
    }

    private fun keep(t: Toast) {}
}

class Defaults(c: Context? = null) {
    init {
        Toast.makeText(c, "twice", Toast.LENGTH_SHORT)
    }
}

val topLevel = { c: Context -> Toast.makeText(c, "top", Toast.LENGTH_SHORT); 1 }

fun topLevelFun(c: Context) {
    Toast.makeText(c, "top fun", Toast.LENGTH_SHORT)
    Other.makeText(c, "other", Toast.LENGTH_SHORT)
}

object Other {
    fun makeText(c: Context, s: String, d: Int) = 1
}
