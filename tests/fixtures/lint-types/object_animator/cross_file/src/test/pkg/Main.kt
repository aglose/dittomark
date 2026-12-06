package test.pkg

import android.animation.ObjectAnimator

fun animateCross(v: CrossFileView) {
    ObjectAnimator.ofFloat(v, "crossProp", 0f, 1f)
    ObjectAnimator.ofFloat(v, "missingCross", 0f, 1f)
}
