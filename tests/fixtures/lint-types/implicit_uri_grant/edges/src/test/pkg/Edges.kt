package test.pkg

import android.app.Activity
import android.content.Intent
import android.content.Intent.ACTION_SEND
import android.content.Intent.EXTRA_STREAM
import android.net.Uri
import android.provider.MediaStore
import android.view.View

class Launcher {
    fun launch(i: Intent) {}
}

class Edges : Activity() {
    private val launcher = Launcher()

    fun localValFlag(uri: Uri) {
        val fl = Intent.FLAG_GRANT_READ_URI_PERMISSION
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.addFlags(fl)
        startActivity(intent)
    }

    fun localVarFlag(uri: Uri) {
        var fl = 0
        fl = Intent.FLAG_GRANT_READ_URI_PERMISSION
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.addFlags(fl)
        startActivity(intent)
    }

    fun localValAction(uri: Uri) {
        val a = Intent.ACTION_SEND
        val intent = Intent(a)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    fun staticImports(uri: Uri) {
        val intent = Intent(ACTION_SEND)
        intent.putExtra(EXTRA_STREAM, uri)
        startActivity(intent)
    }

    fun newTask(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        startActivity(intent)
    }

    fun captureTwoAdds(uri: Uri) {
        val intent = Intent(MediaStore.ACTION_IMAGE_CAPTURE)
        intent.putExtra(MediaStore.EXTRA_OUTPUT, uri)
        intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        intent.addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
        startActivityForResult(intent, 3)
    }

    fun getterFlags(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.setFlags(intent.getFlags() or Intent.FLAG_ACTIVITY_NEW_TASK)
        startActivity(intent)
    }

    fun propFlagsOr(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.flags = intent.flags or Intent.FLAG_ACTIVITY_NEW_TASK
        startActivity(intent)
    }

    fun propFlagsPlusEq(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.flags += Intent.FLAG_ACTIVITY_NEW_TASK
        startActivity(intent)
    }

    fun withBundle(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent, null)
    }

    fun clickLambda(v: View, uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        v.setOnClickListener { startActivity(intent) }
    }

    fun chooserAlso(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        Intent.createChooser(intent, null).also { startActivity(it) }
    }

    fun customLaunch(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        launcher.launch(intent)
    }

    fun arrayEscape(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivities(arrayOf(intent))
        startActivity(intent)
    }

    fun ifExpr(uri: Uri, b: Boolean) {
        val intent = if (b) Intent(Intent.ACTION_SEND) else Intent(Intent.ACTION_VIEW)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    fun withFlags(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        with(intent) {
            putExtra(Intent.EXTRA_STREAM, uri)
            flags = Intent.FLAG_GRANT_READ_URI_PERMISSION
        }
        startActivity(intent)
    }

    fun runStyle(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.run {
            putExtra(Intent.EXTRA_STREAM, uri)
        }
        startActivity(intent)
    }

    fun nestedApply(uri: Uri) {
        val outer = Intent(Intent.ACTION_SEND).apply {
            putExtra(Intent.EXTRA_STREAM, uri)
            val inner = Intent().apply {
                flags = Intent.FLAG_GRANT_READ_URI_PERMISSION
            }
            startActivity(inner)
        }
        startActivity(outer)
    }

    fun applyDynFlags(uri: Uri, f: Int) {
        val intent = Intent(Intent.ACTION_SEND).apply {
            putExtra(Intent.EXTRA_STREAM, uri)
            addFlags(f)
        }
        startActivity(intent)
    }

    fun tryLaunch(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        try {
            startActivity(intent)
        } catch (e: Exception) {
        }
    }

    fun dataSet(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.data = uri
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    fun sendMultipleList(uris: ArrayList<Uri>) {
        val intent = Intent(Intent.ACTION_SEND_MULTIPLE)
        intent.putParcelableArrayListExtra(Intent.EXTRA_STREAM, uris)
        startActivity(Intent.createChooser(intent, "share"))
    }

    fun captureSecureWriteOnly(uri: Uri) {
        val intent = Intent(MediaStore.ACTION_VIDEO_CAPTURE).apply {
            putExtra(MediaStore.EXTRA_OUTPUT, uri)
            flags = Intent.FLAG_GRANT_WRITE_URI_PERMISSION
        }
        startActivityForResult(intent, 4)
    }

    var prop: Intent
        get() {
            val intent = Intent(Intent.ACTION_SEND)
            intent.putExtra(Intent.EXTRA_STREAM, Uri.EMPTY)
            startActivity(intent)
            return Intent()
        }
        set(value) {}

    init {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, Uri.EMPTY)
        startActivity(intent)
    }

    companion object {
        fun share(a: Activity, uri: Uri) {
            val intent = Intent(Intent.ACTION_SEND)
            intent.putExtra(Intent.EXTRA_STREAM, uri)
            a.startActivity(intent)
        }
    }
}
