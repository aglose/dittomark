package test.pkg

import android.content.Context
import android.view.View
import android.widget.TextView

class BadView(ctx: Context) : View(ctx) {
    override fun getContentDescription(): CharSequence = "bad"
}

class BadTextView(ctx: Context) : TextView(ctx) {
    override fun getContentDescription(): CharSequence? = null
}

class OkNotView {
    fun getContentDescription(): CharSequence = "ok"
}

class OkWithParams(ctx: Context) : View(ctx) {
    fun getContentDescription(flag: Boolean): CharSequence = "ok"
}
