package test.pkg

import android.annotation.SuppressLint
import android.os.Build
import android.os.Build.VERSION.SDK_INT
import android.os.Build.VERSION_CODES
import android.os.Build.VERSION_CODES.O
import android.os.ext.SdkExtensions
import androidx.annotation.ChecksSdkIntAtLeast

const val MY_30 = 30

@JvmField val jvmFieldSdk = SDK_INT >= Build.VERSION_CODES.R
@JvmField val jvmFieldNum = SDK_INT >= 30
@JvmField val jvmFieldGt = SDK_INT > 29
@JvmField val jvmFieldExt = SdkExtensions.getExtensionVersion(Build.VERSION_CODES.R) >= 4
@JvmField val jvmFieldExtAlias = SdkExtensions.getExtensionVersion(Build.VERSION_CODES.R)
@JvmField val jvmFieldAd = SdkExtensions.getExtensionVersion(SdkExtensions.AD_SERVICES) >= 2
@JvmField
@ChecksSdkIntAtLeast(api = Build.VERSION_CODES.R)
val jvmFieldAnnotated = SDK_INT >= Build.VERSION_CODES.R

val nonJvmFieldProp = SDK_INT >= Build.VERSION_CODES.R

fun isAtLeastO(): Boolean = SDK_INT >= Build.VERSION_CODES.O
fun isAtLeastRBlock(): Boolean {
    return SDK_INT >= 30
}
fun isGreaterThan29(): Boolean = SDK_INT > 29
fun constRef(): Boolean = SDK_INT >= MY_30
fun shortImportRef(): Boolean = SDK_INT >= O
fun versionCodesRef(): Boolean = SDK_INT >= VERSION_CODES.O
fun constGtRef(): Boolean = SDK_INT > MY_30

fun isAtLeastOAndAbove(action: () -> Unit) {
    if (SDK_INT >= 26) {
        action()
    }
}

fun isAtLeastMinParam(api: Int, action: () -> Unit) {
    if (SDK_INT >= api) {
        action()
    }
}

fun whenCheck(action: () -> Unit) {
    when {
        SDK_INT >= 31 -> action()
    }
}

fun andedCheck(flag: Boolean, action: () -> Unit) {
    if (flag && SDK_INT >= 33) {
        action()
    }
}

fun javaRunnable(r: Runnable) {
    if (SDK_INT >= 29) {
        r.run()
    }
}

fun isExtFun(): Boolean = SdkExtensions.getExtensionVersion(Build.VERSION_CODES.R) >= 2
fun adServicesExt(): Boolean = SdkExtensions.getExtensionVersion(SdkExtensions.AD_SERVICES) >= 2
fun isExtLambda(action: () -> Unit) {
    if (SdkExtensions.getExtensionVersion(Build.VERSION_CODES.R) >= 2) {
        action()
    }
}
fun isExtParam(ver: Int, action: () -> Unit) {
    if (SdkExtensions.getExtensionVersion(Build.VERSION_CODES.R) >= ver) {
        action()
    }
}

fun String.extFunCheck(action: () -> Unit) {
    if (SDK_INT >= 30) {
        action()
    }
}

object LibObj {
    fun objCheck(): Boolean = SDK_INT >= 31
    @JvmField val compStyleField = SDK_INT >= 32
}

class LibHolder {
    fun memberCheck(): Boolean = SDK_INT >= 31
    protected fun protectedCheck(): Boolean = SDK_INT >= 31
    companion object {
        @JvmField val compField = SDK_INT >= 32
        fun compFun(): Boolean = SDK_INT >= 32
    }
}

@ChecksSdkIntAtLeast(api = Build.VERSION_CODES.O)
fun alreadyAnnotated(): Boolean = SDK_INT >= Build.VERSION_CODES.O

private fun privateFun(): Boolean = SDK_INT >= 30
internal fun internalFun(): Boolean = SDK_INT >= 30
fun leqCheck(): Boolean = 30 <= SDK_INT
fun leftAndCheck(flag: Boolean, action: () -> Unit) {
    if (SDK_INT >= 33 && flag) {
        action()
    }
}
fun multiStmtIf(action: () -> Unit) {
    if (SDK_INT >= 26) {
        val x = 1
        action()
    }
}
fun trailingStmtIf(action: () -> Unit) {
    if (SDK_INT >= 26) {
        action()
    }
    println("after")
}
fun interface SamAction { fun go() }
fun kotlinSam(s: SamAction) {
    if (SDK_INT >= 29) {
        s.go()
    }
}

fun qualifiedBuildSdk(): Boolean = Build.VERSION.SDK_INT >= Build.VERSION_CODES.R
fun fqBuildSdk(): Boolean = android.os.Build.VERSION.SDK_INT >= 30

fun blockWithValBeforeReturn(): Boolean {
    val x = 1
    return SDK_INT >= 30
}

fun ifWithLeadingVal(action: () -> Unit) {
    val x = 1
    if (SDK_INT >= 26) {
        action()
    }
}

fun whenWithMultiStmt(action: () -> Unit) {
    when {
        SDK_INT >= 31 -> {
            val x = 1
            action()
        }
    }
}

fun rhsSdkInt(): Boolean = 35 > SDK_INT

@JvmField val sdkIntAlias = Build.VERSION.SDK_INT

@SuppressLint("AnnotateVersionCheck")
fun suppressedLint(): Boolean = SDK_INT >= 30

@Suppress("AnnotateVersionCheck")
fun suppressedKt(): Boolean = SDK_INT >= 30
