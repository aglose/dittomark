package test.pkg

import android.app.Activity
import android.content.Intent
import android.content.Intent.*
import android.net.Uri
import other.pkg.apply

// apply here is other.pkg.apply, not kotlin's
class ShadowApply : Activity() {
    fun shadowed(uri: Uri) {
        val intent = Intent(ACTION_SEND).apply {
            putExtra(EXTRA_STREAM, uri)
        }
        startActivity(intent)
    }

    fun shadowedFlags(uri: Uri) {
        val intent = Intent(ACTION_SEND).apply {
            putExtra(EXTRA_STREAM, uri)
            flags = FLAG_GRANT_READ_URI_PERMISSION
        }
        startActivity(intent)
    }

    fun starImport(uri: Uri) {
        val intent = Intent(ACTION_SEND_MULTIPLE)
        intent.putExtra(EXTRA_STREAM, uri)
        intent.addFlags(FLAG_ACTIVITY_NEW_TASK or FLAG_GRANT_WRITE_URI_PERMISSION)
        startActivity(intent)
    }

    fun unresolved(uri: Uri) {
        val intent = Intent(UNKNOWN_ACTION)
        intent.putExtra(EXTRA_STREAM, uri)
        startActivity(intent)
    }

    fun unresolvedLaunch(uri: Uri) {
        val intent = Intent(ACTION_SEND)
        intent.putExtra(EXTRA_STREAM, uri)
        intent.unknownCall()
        startActivity(intent)
    }

    fun unresolvedFlag(uri: Uri) {
        val intent = Intent(ACTION_SEND)
        intent.putExtra(EXTRA_STREAM, uri)
        intent.addFlags(UNKNOWN_FLAG)
        startActivity(intent)
    }
}
