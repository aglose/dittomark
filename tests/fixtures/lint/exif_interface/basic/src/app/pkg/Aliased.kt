package app.pkg

import android.media.ExifInterface as Exif

fun aliased(path: String): Any = Exif(path).getAttribute(Exif.TAG_MAKE) ?: ""
