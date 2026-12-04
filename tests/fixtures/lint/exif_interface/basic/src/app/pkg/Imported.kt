package app.pkg

import android.media.ExifInterface
import android.media.ExifInterface.TAG_ORIENTATION
import android.media.ExifInterface.ORIENTATION_NORMAL as Normal

class Imported {
    fun read(path: String): Int {
        val exif = ExifInterface(path)
        val a = ExifInterface(path).getAttributeInt(ExifInterface.TAG_ORIENTATION, Normal)
        val b = exif.getAttribute(TAG_ORIENTATION)
        val c: ExifInterface? = null
        val d = ExifInterface::class.java
        val e = listOf(ExifInterface(path), ExifInterface(path)).size
        return a + (b?.length ?: 0) + (c?.hashCode() ?: 0) + d.hashCode() + e
    }

    fun withRef(): Any = ::ExifInterface
}
