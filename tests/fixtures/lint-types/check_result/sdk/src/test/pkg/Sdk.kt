package test.pkg

import android.app.Activity
import android.content.Context
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.Paint
import android.graphics.Rect
import android.net.Uri

fun permissions(context: Context, uri: Uri, pm: PackageManager) {
    context.checkCallingPermission("android.permission.CAMERA")
    context.checkCallingOrSelfPermission("android.permission.CAMERA")
    context.checkPermission("android.permission.CAMERA", 1, 2)
    context.checkCallingUriPermission(uri, 1)
    context.checkUriPermission(uri, 1, 2, 3)
    context.checkUriPermission(uri, "a", "b", 1, 2, 3)
    context.checkSelfPermission("android.permission.CAMERA")
    context.enforceCallingPermission("android.permission.CAMERA", "no")
    pm.checkPermission("android.permission.CAMERA", "test.pkg")
    pm.checkSignatures(1, 2)
    pm.checkSignatures("a", "b")
    pm.isPermissionRevokedByPolicy("android.permission.CAMERA", "test.pkg")
    val granted = context.checkCallingPermission("android.permission.CAMERA")
    if (context.checkCallingPermission("android.permission.CAMERA") == PackageManager.PERMISSION_GRANTED) {
        println(granted)
    }
}

fun graphics(rect: Rect, other: Rect, bitmap: Bitmap, paint: Paint) {
    rect.intersect(other)
    rect.intersect(1, 2, 3, 4)
    rect.setIntersect(rect, other)
    rect.intersects(1, 2, 3, 4)
    rect.union(other)
    bitmap.extractAlpha()
    bitmap.extractAlpha(paint, IntArray(2))
    bitmap.recycle()
    val ok = rect.intersect(other)
    println(ok)
}

class Screen : Activity() {
    fun inside(uri: Uri) {
        checkCallingPermission("android.permission.CAMERA")
        this.checkCallingPermission("android.permission.CAMERA")
        checkCallingUriPermission(uri, 1)
        applicationContext.checkCallingPermission("android.permission.CAMERA")
        packageManager.checkSignatures(1, 2)
        with(applicationContext) {
            checkCallingPermission("android.permission.CAMERA")
        }
        applicationContext.apply {
            checkCallingPermission("android.permission.CAMERA")
        }
        applicationContext.run {
            checkCallingPermission("android.permission.CAMERA")
        }
        applicationContext.let {
            it.checkCallingPermission("android.permission.CAMERA")
        }
        applicationContext.also {
            it.checkCallingPermission("android.permission.CAMERA")
        }
    }
}

class MyContext(base: Context) : android.content.ContextWrapper(base) {
    override fun checkCallingPermission(permission: String): Int {
        return 0
    }

    fun use() {
        checkCallingPermission("android.permission.CAMERA")
        checkCallingOrSelfPermission("android.permission.CAMERA")
    }
}

fun wrapped(context: MyContext, wrapper: android.content.ContextWrapper) {
    context.checkCallingPermission("android.permission.CAMERA")
    wrapper.checkCallingPermission("android.permission.CAMERA")
    wrapper.checkCallingOrSelfPermission("android.permission.CAMERA")
}
