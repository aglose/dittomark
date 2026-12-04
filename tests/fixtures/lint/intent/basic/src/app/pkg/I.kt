package app.pkg

import android.app.Activity
import android.content.Intent
import android.net.Uri

class A : Activity() {
    fun a(uri: Uri) {
        val intent = Intent()
        intent.setData(uri)
        intent.setType("text/plain")
    }
    fun b(uri: Uri) {
        val intent = Intent()
        intent.data = uri
        intent.type = "text/plain"
    }
    fun c(uri: Uri) {
        val intent = Intent().apply {
            data = uri
            type = "text/plain"
        }
    }
    fun d(uri: Uri) {
        val intent = Intent().setData(uri).setType("text/plain")
    }
    fun e(uri: Uri) {
        val intent = Intent(Intent.ACTION_VIEW, uri)
        intent.setType("text/plain")
    }
    fun f(uri: Uri) {
        startActivity(Intent(Intent.ACTION_VIEW, uri).setType("a").setData(uri).putExtra("x", 1).setType("b"))
    }
    fun g(uri: Uri, c: Boolean) {
        val intent = Intent()
        if (c) {
            intent.setData(uri)
        } else {
            intent.setType("a")
        }
        intent.setType(null)
        intent.setData(null)
    }
    fun h(uri: Uri, c: Boolean) {
        val intent = Intent()
        if (c) intent.setData(uri) else intent.setType("a")
        if (c) intent.setType("b")
    }
    fun i(uri: Uri) {
        Intent().also { it.setData(uri); it.setType("x") }
        Intent().let { it.setData(uri); it.setType("x") }
        with(Intent()) { setData(uri); setType("x") }
    }
}
