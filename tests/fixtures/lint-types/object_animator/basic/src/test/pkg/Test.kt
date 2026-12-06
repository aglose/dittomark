package test.pkg

import android.animation.ArgbEvaluator
import android.animation.FloatArrayEvaluator
import android.animation.FloatEvaluator
import android.animation.IntArrayEvaluator
import android.animation.IntEvaluator
import android.animation.Keyframe
import android.animation.ObjectAnimator
import android.animation.PointFEvaluator
import android.animation.PropertyValuesHolder
import android.animation.TypeEvaluator
import android.annotation.SuppressLint
import android.graphics.PointF
import android.view.View
import androidx.annotation.Keep

class TargetView {
    fun setMissingKeep(value: Float) {}
    fun setWrongType(value: Int) {}
    fun setNullableFloat(value: Float?) {}

    @Keep
    fun setKept(value: Float) {}

    var kotlinUnkept: Float = 0f

    @Keep
    var kotlinKept: Float = 0f

    @set:Keep
    var kotlinSetKept: Float = 0f

    var kotlinWrongType: Int = 0

    fun setPoint(p: PointF) {}
    fun setMulti(arr: FloatArray) {}
    fun setMultiInt(arr: IntArray) {}

    @Keep
    fun setColor(argb: Int) {}

    @Keep
    fun setCount(n: Int) {}

    companion object {
        @JvmStatic
        fun setStaticProp(value: Float) {}
    }
}

@Keep
class KeptView {
    fun setProp(value: Float) {}
}

open class BaseAnim {
    fun setBaseProp(value: Float) {}
}

class SubAnim : BaseAnim()

class CustomEval : TypeEvaluator<Float> {
    override fun evaluate(fraction: Float, startValue: Float, endValue: Float): Float = startValue
}

const val CONST_PROP = "missingProp"

fun testAnimator(v: TargetView, kv: KeptView, sub: SubAnim, androidView: View) {
    ObjectAnimator.ofFloat(v, "missingProp", 0f, 1f)
    ObjectAnimator.ofFloat(v, CONST_PROP, 0f, 1f)
    ObjectAnimator.ofFloat(v, "wrongType", 0f, 1f)
    ObjectAnimator.ofFloat(v, "nullableFloat", 0f, 1f)
    ObjectAnimator.ofFloat(v, "staticProp", 0f, 1f)
    ObjectAnimator.ofFloat(v, "missingKeep", 0f, 1f)
    ObjectAnimator.ofFloat(v, "missingKeep", 0f, 2f)
    ObjectAnimator.ofFloat(v, "kept", 0f, 1f)
    ObjectAnimator.ofFloat(v, "kotlinUnkept", 0f, 1f)
    ObjectAnimator.ofFloat(v, "kotlinKept", 0f, 1f)
    ObjectAnimator.ofFloat(v, "kotlinSetKept", 0f, 1f)
    ObjectAnimator.ofFloat(v, "kotlinWrongType", 0f, 1f)
    ObjectAnimator.ofInt(v, "count", 0, 10)
    ObjectAnimator.ofArgb(v, "color", 0, 1)
    ObjectAnimator.ofObject(v, "point", PointFEvaluator(), PointF())
    ObjectAnimator.ofObject(v, "missingKeep", FloatEvaluator(), 0f, 1f)
    ObjectAnimator.ofObject(v, "wrongType", IntEvaluator(), 0, 1)
    ObjectAnimator.ofObject(v, "color", ArgbEvaluator(), 0, 1)
    ObjectAnimator.ofObject(v, "multi", FloatArrayEvaluator(), floatArrayOf(0f), floatArrayOf(1f))
    ObjectAnimator.ofObject(v, "multiInt", IntArrayEvaluator(), intArrayOf(0), intArrayOf(1))
    // Custom evaluator -> ignored by ObjectAnimatorDetector.
    ObjectAnimator.ofObject(v, "noSuchWithCustomEval", CustomEval(), 0f, 1f)

    ObjectAnimator.ofMultiFloat(v, "multi", arrayOf(floatArrayOf(0f, 1f)))
    ObjectAnimator.ofMultiInt(v, "multiInt", arrayOf(intArrayOf(0, 1)))
    ObjectAnimator.ofPropertyValuesHolder(
        v,
        PropertyValuesHolder.ofFloat("pvhMissing", 0f, 1f),
        PropertyValuesHolder.ofInt("wrongType", 0, 1),
        PropertyValuesHolder.ofObject("point", PointFEvaluator(), PointF())
    )
    // PropertyValuesHolder.ofKeyframe is explicitly ignored by isHolderConstructionMethod.
    val kfHolder = PropertyValuesHolder.ofKeyframe("noSuchKeyframe", Keyframe.ofFloat(0f, 0f))
    ObjectAnimator.ofPropertyValuesHolder(v, kfHolder)

    val h = PropertyValuesHolder.ofFloat("pvhLocalMissing", 0f, 1f)
    ObjectAnimator.ofPropertyValuesHolder(v, h)

    ObjectAnimator.ofFloat(kv, "prop", 0f, 1f)
    ObjectAnimator.ofFloat(sub, "baseProp", 0f, 1f)
    ObjectAnimator.ofFloat(androidView, "alpha", 0f, 1f)
}

@SuppressLint("ObjectAnimatorBinding")
fun testSuppressedBinding(v: TargetView) {
    ObjectAnimator.ofFloat(v, "missingProp", 0f, 1f)
}

class SuppressedKeepView {
    @SuppressLint("AnimatorKeep")
    fun setSuppressedKeep(value: Float) {}
}

fun testSuppressedKeep(s: SuppressedKeepView) {
    ObjectAnimator.ofFloat(s, "suppressedKeep", 0f, 1f)
}
