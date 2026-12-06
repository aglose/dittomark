package test.pkg

import android.app.Activity
import android.app.PictureInPictureParams
import android.graphics.Rect

class PipActivity : Activity() {
    fun configurePip(bounds: Rect) {
        val params = PictureInPictureParams.Builder()
            .setAutoEnterEnabled(true)
            .setSourceRectHint(bounds)
            .build()
        setPictureInPictureParams(params)
    }
}
