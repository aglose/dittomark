package test.pkg

import android.net.Uri

fun String.toUri(): Uri = Uri.parse(this)

class Conflict {
    fun f() {
        Uri.parse("conflict")
    }
}
