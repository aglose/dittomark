package app.pkg

import android.media.*

fun star(path: String): Any {
    val exif = ExifInterface(path)
    return exif.getAttribute(ExifInterface.TAG_MAKE) ?: ""
}
