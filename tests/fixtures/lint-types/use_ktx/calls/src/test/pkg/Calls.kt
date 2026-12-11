package test.pkg

import android.app.Activity
import android.graphics.Bitmap
import android.graphics.Color
import android.graphics.drawable.ColorDrawable
import android.net.Uri
import android.text.Spanned
import android.text.TextUtils
import android.view.View
import androidx.core.text.HtmlCompat
import androidx.navigation.Navigation
import java.util.Locale

class Calls {
    fun uris(s: String, nullable: String?, any: Any) {
        Uri.parse("https://example.com")
        Uri.parse(s)
        Uri.parse(nullable)
        Uri.parse(nullable!!)
        Uri.parse("a" + s)
        Uri.parse(any.toString())
        Uri.parse(name())
        Uri.parse(maybe())
        android.net.Uri.parse("x")
        val literal = "y"
        Uri.parse(literal)
    }

    fun name(): String = "n"
    fun maybe(): String? = null

    fun text(s: String, locale: Locale, spanned: Spanned) {
        TextUtils.getTrimmedLength(s)
        TextUtils.isDigitsOnly("12")
        TextUtils.htmlEncode(s)
        TextUtils.getLayoutDirectionFromLocale(locale)
        HtmlCompat.fromHtml(s, 0, null, null)
        HtmlCompat.fromHtml(s, 0)
        HtmlCompat.toHtml(spanned, 0)
    }

    fun graphics(bitmap: Bitmap, width: Int) {
        Bitmap.createBitmap(10, 20, Bitmap.Config.ARGB_8888)
        Bitmap.createBitmap(width, width, Bitmap.Config.RGB_565)
        Bitmap.createScaledBitmap(bitmap, 5, 5, true)
        ColorDrawable(0xFF0000)
        ColorDrawable(width)
        ColorDrawable()
        Color.parseColor("#ffffff")
        Color.toArgb(1L)
        val c = Color.parseColor("#000000")
        println(c)
    }

    fun nav(activity: Activity, view: View) {
        Navigation.findNavController(activity, 1)
        Navigation.findNavController(view)
    }
}
