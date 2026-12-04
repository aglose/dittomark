package app.pkg

import android.media.ExifInterface.*
import android.media.ExifInterfaceX
import androidx.exifinterface.media.ExifInterface.TAG_MAKE as AndroidxMake

fun starMember(): String = TAG_MODEL + AndroidxMake
