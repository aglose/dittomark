package app.pkg

import android.app.Activity
import android.content.Intent
import android.net.Uri

class L : Activity() {
    fun l1(uri: Uri) {
        val intent = Intent()
        intent.setData(uri)
        window.decorView.post { intent.setType("x") }
    }
    fun l2(uri: Uri) {
        val intent = Intent()
        intent.setData(uri)
        window.decorView.post { intent.setType("x"); println() }
    }
    fun l3(uri: Uri) {
        val intent = Intent()
        window.decorView.post { intent.setData(uri); intent.setType("x") }
    }
    fun l4(uri: Uri) {
        val intent = Intent()
        window.decorView.post { intent.setData(uri) }
        window.decorView.post { intent.setType("x") }
    }
    fun l5(uri: Uri) {
        val intent = Intent()
        window.decorView.post { println(); intent.setData(uri) }
        window.decorView.post { intent.setType("x") }
    }
    fun l6(uri: Uri) {
        val intent = Intent()
        intent.setData(uri)
        window.decorView.post { println(); intent.setType("x") }
    }
    fun l7(uri: Uri) {
        val intent = Intent()
        window.decorView.post { intent.setData(uri); println() }
        intent.setType("x")
    }
    fun l8(uri: Uri, c: Boolean) {
        val intent = Intent()
        intent.setData(uri)
        if (c) { intent.setType("x") }
    }
    fun l9(uri: Uri, c: Boolean) {
        val intent = Intent()
        intent.setData(uri)
        if (c) { println(); intent.setType("x") }
    }
    fun l10(uri: Uri, c: Boolean) {
        val intent = Intent()
        intent.setData(uri)
        val x = if (c) { intent.setType("x") } else null
    }
}
