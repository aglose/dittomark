package test.pkg

import android.app.Activity
import android.view.View
import android.widget.Button

open class BaseActivity : Activity() {
    fun inheritedClick(v: View) {}
}

class MainActivity : BaseActivity() {
    fun validClick(v: View) {}
    fun validNullableClick(v: View?) {}
    fun validReturnClick(v: View): Boolean = true
    private fun privateClick(v: View) {}
    protected fun protectedClick(v: View) {}
    internal fun internalClick(v: View) {}
    fun wrongParamClick(b: Button) {}
    fun wrongParamClick() {}
    fun unicodeAClick(v: View) {}

    companion object {
        @JvmStatic
        fun staticClick(v: View) {}
    }
}

class NotAnActivity {
    fun nonActivityClick(v: View) {}
}
