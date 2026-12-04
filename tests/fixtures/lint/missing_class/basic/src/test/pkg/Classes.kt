package test.pkg

import android.app.Activity
import android.app.Application
import android.content.Context
import android.util.AttributeSet
import android.view.View

class App : Application()

class MainActivity : Activity()

class Outer {
    class Inner : Activity()
}

class MyView(context: Context, attrs: AttributeSet?) : View(context, attrs)
