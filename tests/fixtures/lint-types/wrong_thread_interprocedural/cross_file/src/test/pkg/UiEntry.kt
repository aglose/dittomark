package test.pkg

import androidx.annotation.UiThread

@UiThread
class UiEntry {
    fun start() {
        Helper().bridge()
    }
}
