package com.example.experimental

import android.annotation.SuppressLint
import androidx.annotation.OptIn as AndroidxOptIn
import androidx.annotation.RequiresOptIn as AndroidxRequiresOptIn

@Retention(AnnotationRetention.BINARY)
@AndroidxRequiresOptIn(level = AndroidxRequiresOptIn.Level.ERROR)
annotation class ErrorMarker

@Retention(AnnotationRetention.BINARY)
@AndroidxRequiresOptIn(level = AndroidxRequiresOptIn.Level.WARNING)
annotation class WarningMarker

@Retention(AnnotationRetention.BINARY)
@AndroidxRequiresOptIn(
    level = AndroidxRequiresOptIn.Level.ERROR,
    message = "Custom opt-in error message"
)
annotation class CustomMsgMarker

@Retention(AnnotationRetention.BINARY)
@kotlin.RequiresOptIn(level = kotlin.RequiresOptIn.Level.ERROR)
annotation class KotlinOnlyMarker

class ApiHolder {
    @ErrorMarker
    fun errorMethod(): Int = 1

    @WarningMarker
    fun warningMethod(): Int = 2

    @CustomMsgMarker
    fun customMsgMethod() {}

    @KotlinOnlyMarker
    fun kotlinMarkerMethod() {}

    @ErrorMarker
    @JvmField
    val errorField: Int = 42

    @ErrorMarker
    val errorProp: Int = 99
}

@ErrorMarker
open class ExperimentalClass {
    fun memberOfExpClass() {}
}

open class BaseWithExpMethod {
    @ErrorMarker
    open fun overridableExp() {}
}

fun interface ExpSam {
    @ErrorMarker
    fun run()
}

fun acceptSam(sam: ExpSam) {}

// --- Unsafe usages ---
fun unsafeCalls(h: ApiHolder) {
    h.errorMethod()
    h.warningMethod()
    h.customMsgMethod()
    h.kotlinMarkerMethod() // kotlin.RequiresOptIn: ignored in Kotlin!
    val a = h.errorField
    val b = h.errorProp
    val c = ExperimentalClass()
    c.memberOfExpClass()
    acceptSam { }
}

class UnsafeSub : ExperimentalClass()

class UnsafeOverride : BaseWithExpMethod() {
    override fun overridableExp() {}
}

// --- Safe usages: @androidx.annotation.OptIn ---
@AndroidxOptIn(markerClass = [ErrorMarker::class, WarningMarker::class])
fun safeWithAndroidxOptIn(h: ApiHolder) {
    h.errorMethod()
    h.warningMethod()
}

// --- Propagation: annotated with @ErrorMarker itself ---
@ErrorMarker
fun safeWithPropagation(h: ApiHolder) {
    h.errorMethod()
    h.warningMethod() // NOT opted in to WarningMarker!
}

// --- Class-level @OptIn ---
@AndroidxOptIn(markerClass = [ErrorMarker::class])
class SafeClass {
    fun insideClass(h: ApiHolder) {
        h.errorMethod()
    }
}

// --- Check @kotlin.OptIn vs @androidx.annotation.OptIn ---
@kotlin.OptIn(ErrorMarker::class)
fun withKotlinOptIn(h: ApiHolder) {
    h.errorMethod()
}

// --- Suppressed ---
@SuppressLint("UnsafeOptInUsageError")
fun suppressedError(h: ApiHolder) {
    h.errorMethod()
}

@Suppress("UnsafeOptInUsageWarning")
fun suppressedWarning(h: ApiHolder) {
    h.warningMethod()
}
