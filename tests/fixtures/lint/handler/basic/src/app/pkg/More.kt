package app.pkg

import android.os.Handler as H
import app.pkg.base.BaseHandler

open class MyHandler : H()

class Holder {
    val a = object : Runnable, H() { override fun run() {} }
    val b = object : MyHandler() {}
    val c = object : BaseHandler() {}
    inner class FromOther : BaseHandler()
    inner class Deep : Mid()
    open inner class Mid : MyHandler()

    fun f() {
        class L {
            inner class InLocal : H()
        }
        val r = Runnable { val x = object : H() {} }
    }
}

interface Iface {
    class InIface : H()
}

fun top() = object : H() {}
