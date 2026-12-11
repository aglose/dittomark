package test.pkg

import android.Manifest
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.os.Build
import android.os.Bundle
import android.view.Gravity
import android.view.View
import androidx.annotation.RequiresApi
import androidx.annotation.RequiresPermission
import java.util.Objects

// H1: D8 backported methods (no core library desugaring needed)
fun backports(a: Int, b: Int, s: String?): Int {
    val h = java.lang.Long.hashCode(5L)            // API 24, backported
    val m = Math.floorMod(a, b)                    // API 24, backported
    val o = Objects.requireNonNullElse(s, "x")     // API 30, backported
    val l = java.util.List.of(1, 2)                // API 30, backported
    val u = Integer.toUnsignedLong(a)              // API 26, backported
    return h + m + o.length + l.size + u.toInt()
}

// H2: benign constant usages
fun benign(ctx: Context, intent: Intent): PendingIntent {
    val g = Gravity.START
    return PendingIntent.getActivity(ctx, 0, intent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE or g)
}

fun inCondition(x: Int): Boolean {
    if (x == View.IMPORTANT_FOR_AUTOFILL_NO) return true     // API 26 constant in an if condition
    return when (x) {
        View.IMPORTANT_FOR_AUTOFILL_YES -> true              // API 26 constant as a when case
        else -> false
    }
}

// H3: inlined constant in an annotation
@RequiresPermission(Manifest.permission.POST_NOTIFICATIONS)
fun annotated() {}

// H4: non-inlined static field / enum constant: lint says NewApi, not InlinedApi
fun nonInlined(): Any {
    val abis = Build.SUPPORTED_ABIS
    return Bitmap.Config.HARDWARE to abis
}

// H5: message's "current min" inside @RequiresApi
@RequiresApi(26)
fun insideRequires(view: View) {
    view.setAutofillHints("a")              // API 26: fine
    view.setTransitionAlpha(1f)             // API 29: reported, current min is 26
    val c = View.SCROLL_CAPTURE_HINT_AUTO   // API 30 inlined
}

// H6: super call from an override
class MyView(ctx: Context) : View(ctx) {
    override fun onProvideAutofillStructure(structure: android.view.ViewStructure?, flags: Int) {
        super.onProvideAutofillStructure(structure, flags)   // API 26
    }
}

// H7: receiver-specific lookup
fun bundle(b: Bundle): String? = b.getString("k", "d")

// H8: version check held in a local
fun localCheck(view: View) {
    val isO = Build.VERSION.SDK_INT >= Build.VERSION_CODES.O
    if (isO) {
        view.setTooltipText("x")
    }
}
