package app.pkg

import android.os.Handler
import android.os.Looper
import android.os.Message

class TopLevel : Handler()

class Outer {
    inner class InnerH : Handler() {
        override fun handleMessage(msg: Message) {}
    }

    class Nested : Handler()

    object Obj : Handler()

    companion object : Handler()

    inner class WithLooper(looper: Looper) : Handler(looper)

    inner class WithNullableLooper(looper: Looper?) : Handler(looper!!)

    inner class Secondary : Handler {
        constructor(looper: android.os.Looper) : super(looper)
        constructor() : super()
    }

    inner class Qualified : android.os.Handler()

    inner class Sub : InnerH()

    inner class Callback(cb: Handler.Callback) : Handler(cb)

    val anon = object : Handler() {
        override fun handleMessage(msg: Message) {}
    }

    val anonLooper = object : Handler(Looper.getMainLooper()) {}

    fun method() {
        val a = object : Handler() {}
        val b = object : Handler(Looper.myLooper()!!) {}
        class LocalH : Handler()
        val c = object : Runnable {
            override fun run() {}
            inner class InLiteral : Handler()
        }
        val d = object : Handler(), Runnable { override fun run() {} }
    }

    abstract inner class AbstractH : Handler()
    inner class Plain
}
