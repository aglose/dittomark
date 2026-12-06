package test.pkg

import androidx.annotation.Keep

class CustomMotionView {
    fun setMotionProp(v: Float) {}
    @Keep
    fun setKeptMotionProp(v: Float) {}
}
