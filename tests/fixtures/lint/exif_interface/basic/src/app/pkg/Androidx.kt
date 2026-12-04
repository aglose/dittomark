package app.pkg

import androidx.exifinterface.media.ExifInterface

fun androidx(path: String): Any = ExifInterface(path).getAttribute(ExifInterface.TAG_MAKE) ?: ""
