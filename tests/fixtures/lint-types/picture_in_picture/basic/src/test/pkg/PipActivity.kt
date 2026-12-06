package test.pkg

import android.app.Activity
import android.app.PictureInPictureParams

class PipActivity : Activity() {
    fun startPip() {
        val params = PictureInPictureParams.Builder().build()
        enterPictureInPictureMode(params)
    }
}
