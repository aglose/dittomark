package test.pkg

import android.content.Context
import android.view.View
import android.widget.TextView

open class CustomTextView(ctx: Context) : TextView(ctx)
class MySubTextView(ctx: Context) : CustomTextView(ctx)
class MyCustomView(ctx: Context) : View(ctx)
class NotAView
