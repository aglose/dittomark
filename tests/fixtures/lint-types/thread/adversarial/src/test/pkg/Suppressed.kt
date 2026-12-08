@file:Suppress("ThreadConstraint", "StaticInitializerThreadConstraint")
package test.pkg

import androidx.annotation.UiThread

class FileSuppressed(val l: L) {
    @UiThread fun f() { l.w() }
}

val fs1 = L().w()
