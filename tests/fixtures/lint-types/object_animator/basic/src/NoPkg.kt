import android.animation.ObjectAnimator

class UnpackagedTarget {
    fun setProp(v: Float) {}
}

fun testUnpackaged(u: UnpackagedTarget) {
    // Classes with no package dot are skipped by ObjectAnimatorDetector.
    ObjectAnimator.ofFloat(u, "missing", 0f, 1f)
    ObjectAnimator.ofFloat(u, "prop", 0f, 1f)
}
