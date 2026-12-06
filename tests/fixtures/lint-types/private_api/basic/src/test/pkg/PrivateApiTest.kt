package test.pkg

import android.graphics.Rect
import android.os.Build
import android.view.View

class PrivateApiTest {
    fun testForName(cl: ClassLoader) {
        Class.forName("com.android.internal.R")
        Class.forName("android.app.ActivityThread")
        Class.forName("android.view.View")
        cl.loadClass("android.app.ActivityThread")
    }

    fun testMethods() {
        View::class.java.getDeclaredMethod("applyInsets", Rect::class.java)
        // Boxed `.java` parameter descriptors must stay boxed (not match primitive `(Z)` / `(IIII)`).
        View::class.java.getDeclaredMethod("buildDrawingCacheImpl", Boolean::class.java)
        View::class.java.getDeclaredMethod(
            "internalSetPadding",
            Int::class.java,
            Int::class.java,
            Int::class.java,
            Int::class.java
        )
        // `javaPrimitiveType` and `.TYPE` unbox to primitive JVM descriptors.
        View::class.java.getDeclaredMethod("buildDrawingCacheImpl", Boolean::class.javaPrimitiveType)
        View::class.java.getDeclaredMethod("buildDrawingCacheImpl", java.lang.Boolean.TYPE)
        View::class.java.getDeclaredMethod(
            "internalSetPadding",
            Int::class.javaPrimitiveType,
            Int::class.javaPrimitiveType,
            Int::class.javaPrimitiveType,
            Int::class.javaPrimitiveType
        )
        View::class.java.getDeclaredMethod("destroyHardwareResources")
        View::class.java.getDeclaredMethod("clearAccessibilityFocus")
        View::class.java.getDeclaredMethod("fitsSystemWindows")
        View::class.java.getDeclaredMethod("getId")

        if (Build.VERSION.SDK_INT <= 28) {
            View::class.java.getDeclaredMethod(
                "internalSetPadding",
                Integer.TYPE,
                Integer.TYPE,
                Integer.TYPE,
                Integer.TYPE
            )
        }

        Class.forName("android.app.ActivityThread").getDeclaredMethod("currentActivityThread")
    }

    fun testFields() {
        View::class.java.getDeclaredField("CONTENT_CAPTURE_LOG_TAG")
        View::class.java.getDeclaredField("DEBUG_DRAW")
        View::class.java.getDeclaredField("DBG")
    }
}
