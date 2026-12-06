package test.pkg

import android.content.pm.PackageManager
import androidx.annotation.RequiresFeature

@RequiresFeature(
    name = PackageManager.FEATURE_CAMERA,
    enforcement = "android.content.pm.PackageManager#hasSystemFeature"
)
fun takePhoto() {}

@RequiresFeature(name = "android.hardware.nfc", enforcement = "isNfcEnabled")
fun readNfc() {}

fun isNfcEnabled(name: String): Boolean = false

fun hasCameraHelper(pm: PackageManager): Boolean =
    pm.hasSystemFeature(PackageManager.FEATURE_CAMERA)

fun hasFeatureHelper(pm: PackageManager, name: String): Boolean =
    pm.hasSystemFeature(name)

inline fun withFeature(pm: PackageManager, name: String, block: () -> Unit) {
    if (pm.hasSystemFeature(name)) {
        block()
    }
}

@RequiresFeature(name = "feat.x", enforcement = "hasFeat")
class FeatClass {
    fun doWork() {}
}

fun hasFeat(name: String): Boolean = false

fun unguarded(pm: PackageManager, fc: FeatClass) {
    takePhoto()
    readNfc()
    fc.doWork()
    if (pm.hasSystemFeature(PackageManager.FEATURE_BLUETOOTH)) {
        takePhoto()
    }
}

fun guarded(pm: PackageManager, cond: Boolean, fc: FeatClass) {
    if (pm.hasSystemFeature(PackageManager.FEATURE_CAMERA)) {
        takePhoto()
    }
    if (pm.hasSystemFeature(PackageManager.FEATURE_CAMERA) && cond) {
        takePhoto()
    }
    if (isNfcEnabled("android.hardware.nfc")) {
        readNfc()
    }
    if (hasCameraHelper(pm)) {
        takePhoto()
    }
    if (hasFeatureHelper(pm, PackageManager.FEATURE_CAMERA)) {
        takePhoto()
    }
    withFeature(pm, PackageManager.FEATURE_CAMERA) {
        takePhoto()
    }
    when {
        pm.hasSystemFeature(PackageManager.FEATURE_CAMERA) -> takePhoto()
    }
    if (!hasFeat("feat.x")) {
        return
    }
    fc.doWork()
}
