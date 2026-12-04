package app.pkg

import android.os.Handler
import android.os.Looper

enum class E {
    A {
        inner class X {
            inner class Y : Handler()
        }
    },
    B {
        val x = object : Runnable {
            override fun run() {}
            inner class InLiteral : Handler()
        }
        fun f() {
            class L {
                inner class InLocal : Handler()
            }
        }
    };
    inner class InEnum : Handler()
}

fun localBase() {
    open class LH : Handler()
    class L {
        inner class I : LH()
        open inner class B : Handler()
        inner class J : B()
    }
    val o = object : L.B() {}
}

class Holder {
    val x = run {
        class L {
            inner class I : Handler()
        }
        1
    }
    val r = object : Runnable {
        override fun run() {}
        fun g() {
            class L {
                inner class I2 : Handler()
            }
        }
    }
    val n = object : Handler(null) {}
    val s = object : Handler(Looper.getMainLooper() ?: null) {}
    val t = object : Handler(if (true) Looper.getMainLooper() else Looper.myLooper()!!) {}
}

class WithCompanion {
    companion object {
        open class CH : Handler()
    }
    inner class UsesCompanion : CH()
}
