package app.pkg

fun qualified(path: String, p: android.media.ExifInterface): String? {
    val a = android.media.ExifInterface(path)
    val b = android.media.ExifInterface(path).getAttribute(android.media.ExifInterface.TAG_DATETIME)
    val c: android.media.ExifInterface = a
    val d = android.media.ExifInterface.TAG_MAKE
    val e = android.media.ExifInterface
        .TAG_MODEL.length
    val f = (android.media.ExifInterface(path))?.getAttribute(d)
    val g = android.media.ExifInterface(path)?.getAttribute(d)
    val h = androidx.exifinterface.media.ExifInterface.TAG_MAKE
    return b + c + p + d + e + f + g + h
}

fun typed(list: List<android.media.ExifInterface>): Array<android.media.ExifInterface>? = null
