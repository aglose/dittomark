package foo

import android.app.Activity
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback

// The detector's own test: the method is `handledOnBackPressed` (sic).
class MyCallback(val activity: ComponentActivity) : OnBackPressedCallback(true) {
    override fun handleOnBackPressed() {
        activity.onBackPressed()
    }

    fun handledOnBackPressed() {
        activity.onBackPressed()
        activity.onBackPressedDispatcher.onBackPressed()
    }

    val handledOnBackPressed: Int
        get() {
            activity.onBackPressed()
            return 1
        }
}

class A1 : Activity() {
    fun handledOnBackPressed() {
        onBackPressed()
        this.onBackPressed()
        run { onBackPressed() }
        fun local() {
            onBackPressed()
        }
        val anonymous = fun() { onBackPressed() }
        val o = object : Runnable {
            override fun run() {
                onBackPressed()
            }
        }
        val p = object {
            init {
                onBackPressed()
            }
        }
        val q = object {
            val v = onBackPressed()
        }
        class Local {
            fun x() = onBackPressed()
            val y = onBackPressed()
        }
    }

    fun other() {
        onBackPressed()
    }
}

fun handledOnBackPressed(a: Activity?, onBackPressed: () -> Unit) {
    a!!.onBackPressed()
    onBackPressed()
    onBackPressed.invoke()
    a?.onBackPressed()
    (a)!!.onBackPressed()
}

fun handledOnBackPressed(a: Activity, x: Int = run { a.onBackPressed(); 1 }) {
    val onBackPressed = { }
    onBackPressed()
}
