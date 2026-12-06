package test.pkg

import android.view.View

class PrivateApiTarget25Test {
    fun test() {
        View::class.java.getDeclaredMethod("buildDrawingCacheImpl", Boolean::class.java)
        View::class.java.getDeclaredMethod(
            "internalSetPadding",
            Int::class.java,
            Int::class.java,
            Int::class.java,
            Int::class.java
        )
        View::class.java.getDeclaredMethod("fitsSystemWindows")
    }
}
