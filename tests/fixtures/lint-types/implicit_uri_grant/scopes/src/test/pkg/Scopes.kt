package test.pkg

import android.app.Activity
import android.app.PendingIntent
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.MediaStore
import android.util.Log

class Scopes : Activity() {
    var saved: Intent? = null

    fun applyAction(uri: Uri) {
        val intent = Intent().apply {
            action = Intent.ACTION_SEND
            putExtra(Intent.EXTRA_STREAM, uri)
        }
        startActivity(intent)
    }

    fun applyFlags(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND).apply {
            putExtra(Intent.EXTRA_STREAM, uri)
            flags = Intent.FLAG_GRANT_READ_URI_PERMISSION
        }
        startActivity(intent)
    }

    fun applyAddFlags(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND).apply {
            putExtra(Intent.EXTRA_STREAM, uri)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        startActivity(intent)
    }

    fun applyType(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND).apply {
            type = "image/*"
            putExtra(Intent.EXTRA_STREAM, uri)
        }
        startActivity(intent)
    }

    fun alsoStyle(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND).also {
            it.putExtra(Intent.EXTRA_STREAM, uri)
        }
        startActivity(intent)
    }

    fun withStyle(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        with(intent) {
            putExtra(Intent.EXTRA_STREAM, uri)
        }
        startActivity(intent)
    }

    fun letStyle(uri: Uri) {
        Intent(Intent.ACTION_SEND).let {
            it.putExtra(Intent.EXTRA_STREAM, uri)
            startActivity(it)
        }
    }

    fun copied(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        val copy = Intent(intent)
        copy.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(copy)
    }

    fun pending(ctx: Context, uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        PendingIntent.getActivity(ctx, 0, intent, PendingIntent.FLAG_IMMUTABLE)
    }

    fun ifNeeded(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivityIfNeeded(intent, 0)
    }

    fun storedField(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        saved = intent
        startActivity(intent)
    }

    fun logged(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        Log.d("tag", "x $intent")
        println(intent)
        startActivity(intent)
    }

    fun dynAction(uri: Uri, a: String) {
        val intent = Intent(a)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    fun dynKey(uri: Uri, k: String) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(k, uri)
        startActivity(intent)
    }

    fun viewThenSend(uri: Uri) {
        val intent = Intent(Intent.ACTION_VIEW).setAction(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    fun sendThenView(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.action = Intent.ACTION_VIEW
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    fun extensionUse(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.ext()
        startActivity(intent)
    }

    fun inLambda(uri: Uri) {
        Runnable {
            val intent = Intent(Intent.ACTION_SEND)
            intent.putExtra(Intent.EXTRA_STREAM, uri)
            startActivity(intent)
        }.run()
    }

    fun inIf(uri: Uri, b: Boolean) {
        val intent = Intent(Intent.ACTION_SEND)
        if (b) {
            intent.putExtra(Intent.EXTRA_STREAM, uri)
        }
        startActivity(intent)
    }

    fun captureSetFlags(uri: Uri) {
        val intent = Intent(MediaStore.ACTION_IMAGE_CAPTURE)
        intent.putExtra(MediaStore.EXTRA_OUTPUT, uri)
        intent.setFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        startActivityForResult(intent, 2)
    }

    fun motion(uri: Uri) {
        val intent = Intent("android.media.action.MOTION_PHOTO_CAPTURE")
        intent.putExtra("output", uri)
        startActivityForResult(intent, 2)
    }

    fun captureSendKey(uri: Uri) {
        val intent = Intent(MediaStore.ACTION_IMAGE_CAPTURE)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    fun twoIntents(uri: Uri) {
        val a = Intent(Intent.ACTION_SEND)
        val b = Intent(Intent.ACTION_SEND)
        a.putExtra(Intent.EXTRA_STREAM, uri)
        b.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(a)
        startActivity(b)
    }

    fun reassigned(uri: Uri) {
        var intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent = Intent()
        startActivity(intent)
    }

    fun classNameEsc(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.setClassName("a", "b")
        startActivity(intent)
    }

    fun packageProp(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.`package` = "foo"
        startActivity(intent)
    }

    fun qualifiedCtor(uri: Uri) {
        val intent = android.content.Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    fun chainedFlags(uri: Uri) {
        startActivity(
            Intent(Intent.ACTION_SEND)
                .putExtra(Intent.EXTRA_STREAM, uri)
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        )
    }

    fun chainedNoFlags(uri: Uri) {
        startActivity(
            Intent(Intent.ACTION_SEND)
                .setType("image/*")
                .putExtra(Intent.EXTRA_STREAM, uri)
        )
    }

    fun nullableChain(uri: Uri?) {
        val intent: Intent? = Intent(Intent.ACTION_SEND)
        intent?.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }
}

fun Intent.ext() {}

fun topLevel(ctx: Context, uri: Uri) {
    val intent = Intent(Intent.ACTION_SEND)
    intent.putExtra(Intent.EXTRA_STREAM, uri)
    ctx.startActivity(intent)
}

val topProp = Intent(Intent.ACTION_SEND).putExtra(Intent.EXTRA_STREAM, Uri.EMPTY)
