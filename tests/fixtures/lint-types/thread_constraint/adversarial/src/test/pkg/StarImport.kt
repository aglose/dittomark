package test.pkg

import androidx.annotation.*

class Star(val l: L) {
    @UiThread fun s1() { l.w() }
    @MainThread fun s2() { l.w() }
}

class LocalAnn {
    annotation class UiThread
    @UiThread fun shadowed(l: L) { l.w() }
}

class Shadow2 {
    @UiThread fun localShadow(l: L) {
        class L2 { fun w() = 0 }
        L2().w()
        l.w()
    }
}
