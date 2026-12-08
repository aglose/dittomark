package test.pkg

import android.app.Activity
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.MediaStore

const val MY_SEND = "android.intent.action.SEND"

class Basic : Activity() {
    fun send1(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    fun sendWithRead(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        startActivity(intent)
    }

    fun sendSetAction(uri: Uri) {
        val intent = Intent()
        intent.setAction(Intent.ACTION_SEND_MULTIPLE)
        intent.putParcelableArrayListExtra(Intent.EXTRA_STREAM, arrayListOf(uri))
        startActivity(intent)
    }

    fun sendPropAction(uri: Uri) {
        val intent = Intent()
        intent.action = Intent.ACTION_SEND
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    fun capture(uri: Uri) {
        val intent = Intent(MediaStore.ACTION_IMAGE_CAPTURE)
        intent.putExtra(MediaStore.EXTRA_OUTPUT, uri)
        startActivityForResult(intent, 1)
    }

    fun captureRead(uri: Uri) {
        val intent = Intent(MediaStore.ACTION_VIDEO_CAPTURE)
        intent.putExtra(MediaStore.EXTRA_OUTPUT, uri)
        intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        startActivityForResult(intent, 1)
    }

    fun captureWrite(uri: Uri) {
        val intent = Intent(MediaStore.ACTION_IMAGE_CAPTURE_SECURE)
        intent.putExtra(MediaStore.EXTRA_OUTPUT, uri)
        intent.addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
        startActivityForResult(intent, 1)
    }

    fun captureBoth(uri: Uri) {
        val intent = Intent(MediaStore.ACTION_IMAGE_CAPTURE)
        intent.putExtra(MediaStore.EXTRA_OUTPUT, uri)
        intent.addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION or Intent.FLAG_GRANT_READ_URI_PERMISSION)
        startActivityForResult(intent, 1)
    }

    fun applyStyle(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND).apply {
            putExtra(Intent.EXTRA_STREAM, uri)
        }
        startActivity(intent)
    }

    fun chained(uri: Uri) {
        startActivity(Intent(Intent.ACTION_SEND).putExtra(Intent.EXTRA_STREAM, uri))
    }

    fun chooser(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(Intent.createChooser(intent, "x"))
    }

    fun noLaunch(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
    }

    fun escapes(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        other(intent)
        startActivity(intent)
    }

    fun other(i: Intent) {}

    fun explicitPkg(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.setPackage("foo")
        startActivity(intent)
    }

    fun explicitCtor(ctx: Context, uri: Uri) {
        val intent = Intent(ctx, Basic::class.java)
        intent.action = Intent.ACTION_SEND
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    fun noPayload() {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_TEXT, "hi")
        startActivity(intent)
    }

    fun wrongPayload(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(MediaStore.EXTRA_OUTPUT, uri)
        startActivity(intent)
    }

    fun setFlagsCase(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.setFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        startActivity(intent)
    }

    fun flagsProp(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.flags = Intent.FLAG_GRANT_READ_URI_PERMISSION
        startActivity(intent)
    }

    fun constAction(uri: Uri) {
        val intent = Intent(MY_SEND)
        intent.putExtra("android.intent.extra.STREAM", uri)
        startActivity(intent)
    }

    fun dynFlags(uri: Uri, f: Int) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.addFlags(f)
        startActivity(intent)
    }

    fun ctorUri(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND, uri)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    fun returned(uri: Uri): Intent {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
        return intent
    }

    fun ctx(c: Context, uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        c.startActivity(intent)
    }

    fun component(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.component = ComponentName("a", "b")
        startActivity(intent)
    }

    val field = Intent(Intent.ACTION_SEND)
}
