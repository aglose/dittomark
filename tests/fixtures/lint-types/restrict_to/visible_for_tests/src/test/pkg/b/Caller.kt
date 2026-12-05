package test.pkg.b

import test.pkg.a.Target

class SubTarget : Target() {
    fun subCaller() {
        defaultVis()
        privateVis()
        pkgVis()
        protectedVis()
        noneVis()
    }
}

fun otherPackageCaller(t: Target) {
    t.defaultVis()
    t.privateVis()
    t.pkgVis()
    t.protectedVis()
    t.noneVis()
}
