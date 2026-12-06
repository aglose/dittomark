package test.pkg

import android.app.Activity
import android.app.PictureInPictureParams

object PipHelper {
    fun trackPipAnimationHintView() {}
}

class PipActivity : Activity() {
    fun configurePip() {
        val params = PictureInPictureParams.Builder()
            .setAutoEnterEnabled(true)
            .build()
        setPictureInPictureParams(params)
        PipHelper.trackPipAnimationHintView()
    }
}
