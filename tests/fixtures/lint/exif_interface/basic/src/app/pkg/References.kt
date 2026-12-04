package app.pkg

import android.media.ExifInterface

fun references(path: String): List<Any> = listOf(
    android.media.ExifInterface::getAttribute,
    android.media.ExifInterface::class,
    android.media.ExifInterface::class.java,
    ExifInterface(path)::getAttribute,
    android.media.ExifInterface(path)::getAttribute,
    android.media
        .ExifInterface(path),
    android.media.ExifInterface /* c */ .TAG_MAKE,
    android
        .media.ExifInterface.TAG_MAKE,
    android.media.ExifInterface.TAG_MAKE.length.inc(),
    ExifInterface(path).getAttribute("x")?.length?.inc() ?: 0,
    "a" + ExifInterface(path).hashCode(),
    -ExifInterface(path).hashCode(),
    ExifInterface(path).let { it },
    ExifInterface(path)!!,
    ExifInterface(path) as Any,
    ExifInterface(path)[0],
)

operator fun ExifInterface.get(i: Int): Int = i
