package test.pkg

import android.os.Build
import android.os.Build.VERSION.SDK_INT
import android.os.ext.SdkExtensions

@JvmField val jvmFieldSdk = SDK_INT >= Build.VERSION_CODES.R
fun isAtLeastO(): Boolean = SDK_INT >= Build.VERSION_CODES.O
fun isExtFun(): Boolean = SdkExtensions.getExtensionVersion(Build.VERSION_CODES.R) >= 2
