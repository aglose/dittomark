package test.pkg

import android.view.KeyEvent

fun missingAttrCase(keyCode: Int): Boolean {
    if (keyCode == KeyEvent.KEYCODE_BACK) {
        return true
    }
    return false
}
