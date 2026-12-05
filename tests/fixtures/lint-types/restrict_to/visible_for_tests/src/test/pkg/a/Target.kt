package test.pkg.a

import androidx.annotation.VisibleForTesting

open class Target {
    @VisibleForTesting
    fun defaultVis() {}

    @VisibleForTesting(otherwise = VisibleForTesting.PRIVATE)
    fun privateVis() {}

    @VisibleForTesting(otherwise = VisibleForTesting.PACKAGE_PRIVATE)
    fun pkgVis() {}

    @VisibleForTesting(otherwise = VisibleForTesting.PROTECTED)
    fun protectedVis() {}

    @VisibleForTesting(otherwise = VisibleForTesting.NONE)
    fun noneVis() {}

    fun internalCaller() {
        defaultVis()
        privateVis()
        pkgVis()
        protectedVis()
        noneVis()
    }
}

fun samePackageCaller(t: Target) {
    t.defaultVis()
    t.privateVis()
    t.pkgVis()
    t.protectedVis()
    t.noneVis()
}
