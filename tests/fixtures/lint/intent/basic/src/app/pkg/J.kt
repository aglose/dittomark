package app.pkg

import android.app.Activity
import android.content.Intent
import android.net.Uri

class B : Activity() {
    var field: Intent? = null

    fun a(uri: Uri) {
        val intent = Intent()
        intent.type = null
        intent.setData(uri)
        intent.type = "x"
    }
    fun b(uri: Uri, c: Boolean) {
        val intent = Intent(Intent.ACTION_VIEW, uri)
        if (c) {
            intent.setType("a")
        }
    }
    fun c(uri: Uri, k: Int) {
        val intent = Intent()
        when (k) {
            1 -> intent.setData(uri)
            2 -> intent.setType("a")
        }
        when (k) {
            3 -> { intent.setData(uri); intent.setType("b") }
        }
    }
    fun d(uri: Uri) {
        val intent = Intent()
        intent.setType("a")
        intent.setData(uri)
        intent.setType("b")
        intent.setData(uri)
    }
    fun e(uri: Uri) {
        val intent = Intent(this, B::class.java)
        startActivity(intent)
        intent.setData(uri)
        intent.setDataAndType(uri, "x")
        intent.setType("y")
    }
    fun f(uri: Uri) {
        val intent = Intent("action")
        val other = Intent()
        other.setData(uri)
        intent.setData(uri)
        other.setType("a")
        intent.putExtra("k", 1).setType("b")
    }
    fun g(uri: Uri) {
        val intent = Intent(Intent.ACTION_VIEW, null)
        intent.setType("a")
        val i2 = Intent(Intent.ACTION_VIEW, uri).apply { type = "x" }
    }
    val getter: Intent
        get() {
            val i = Intent()
            i.data = Uri.EMPTY
            i.type = "t"
            return i
        }
    fun h(uri: Uri, c: Boolean) {
        val intent = Intent()
        if (c) {
            intent.data = uri
            intent.type = "x"
        }
        field = intent
    }
    fun i(uri: Uri) {
        val intent = Intent()
        intent.setData(uri)
        window.decorView.post { intent.setType("x") }
    }
    fun j(uri: Uri) {
        Intent().setData(uri).also { it.setType("q") }
        (Intent()).setData(uri)!!.setType("r")
    }
    fun k(uri: Uri) {
        val intent = Intent()
        intent.setData(uri)
        return run { intent.setType("x"); Unit }
    }
}
