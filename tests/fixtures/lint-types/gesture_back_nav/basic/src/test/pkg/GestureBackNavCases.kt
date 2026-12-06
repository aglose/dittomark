package test.pkg

import android.annotation.SuppressLint
import android.app.Activity
import android.view.KeyEvent
import android.view.KeyEvent as KE
import android.view.KeyEvent.KEYCODE_BACK

object CustomKeyEvent {
    const val KEYCODE_BACK = 4
}

class MyActivity : Activity() {
    override fun onKeyDown(keyCode: Int, event: KeyEvent): Boolean {
        if (keyCode == KeyEvent.KEYCODE_BACK) {
            return true
        }
        if (KeyEvent.KEYCODE_BACK == keyCode) {
            return true
        }
        if ((keyCode == KeyEvent.KEYCODE_BACK)) {
            return true
        }
        if (keyCode == (KeyEvent.KEYCODE_BACK)) {
            return true
        }
        if (keyCode != KeyEvent.KEYCODE_BACK) {
            return false
        }
        if (keyCode == KeyEvent.KEYCODE_BACK && event.action == KeyEvent.ACTION_DOWN) {
            return true
        }
        if (keyCode == android.view.KeyEvent.KEYCODE_BACK) {
            return true
        }
        if (keyCode == KE.KEYCODE_BACK) {
            return true
        }
        if (keyCode == KEYCODE_BACK) {
            return true
        }
        if (keyCode == KeyEvent.KEYCODE_HOME) {
            return false
        }
        if (keyCode == CustomKeyEvent.KEYCODE_BACK) {
            return true
        }
        return super.onKeyDown(keyCode, event)
    }

    fun testWhen(keyCode: Int): Boolean {
        when (keyCode) {
            KeyEvent.KEYCODE_BACK -> return true
            else -> {}
        }
        when (keyCode) {
            (KeyEvent.KEYCODE_BACK) -> return true
            else -> {}
        }
        when (keyCode) {
            KeyEvent.KEYCODE_HOME, KeyEvent.KEYCODE_BACK -> return true
            else -> {}
        }
        when (keyCode) {
            KEYCODE_BACK -> return true
            else -> {}
        }
        when {
            keyCode == KeyEvent.KEYCODE_BACK -> return true
            else -> {}
        }
        when {
            keyCode == KEYCODE_BACK -> return true
            else -> {}
        }
        return false
    }

    fun testExprBranches(flag: Boolean): Int {
        val a = if (flag) KeyEvent.KEYCODE_BACK else 0
        val b = if (flag) {
            KeyEvent.KEYCODE_BACK
        } else {
            0
        }
        return a + b
    }

    @SuppressLint("GestureBackNavigation")
    fun suppressed(keyCode: Int): Boolean {
        if (keyCode == KeyEvent.KEYCODE_BACK) {
            return true
        }
        return false
    }
}

fun topLevelHelper(keyCode: Int): Boolean {
    val code = KeyEvent.KEYCODE_BACK
    if (keyCode == KeyEvent.KEYCODE_BACK) {
        return true
    }
    return keyCode == code
}
