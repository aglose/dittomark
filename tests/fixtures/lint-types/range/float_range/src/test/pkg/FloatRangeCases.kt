package test.pkg

import android.view.View
import androidx.annotation.FloatRange

fun fInc(@FloatRange(from = 0.0, to = 1.0) x: Float) {}
fun fExcFrom(@FloatRange(from = 0.0, to = 1.0, fromInclusive = false) x: Float) {}
fun fExcTo(@FloatRange(from = 0.0, to = 1.0, toInclusive = false) x: Float) {}
fun fExcBoth(@FloatRange(from = 0.0, to = 1.0, fromInclusive = false, toInclusive = false) x: Float) {}
fun fMinOnly(@FloatRange(from = 0.0) x: Double) {}
fun fMinExc(@FloatRange(from = 0.0, fromInclusive = false) x: Double) {}
fun fMaxOnly(@FloatRange(to = 1.0) x: Double) {}
fun fMaxExc(@FloatRange(to = 1.0, toInclusive = false) x: Double) {}

fun testFloatRange(v: View, unknown: Float) {
    fInc(-0.1f)
    fInc(0.0f)
    fInc(1.0f)
    fInc(1.1f)
    fInc(0f)
    fInc(1f)

    fExcFrom(0.0f)
    fExcFrom(0.01f)
    fExcFrom(1.0f)

    fExcTo(0.0f)
    fExcTo(0.99f)
    fExcTo(1.0f)

    fExcBoth(0.0f)
    fExcBoth(0.5f)
    fExcBoth(1.0f)

    fMinOnly(-0.5)
    fMinOnly(0.0)
    fMinExc(0.0)
    fMinExc(0.1)

    fMaxOnly(1.5)
    fMaxOnly(1.0)
    fMaxExc(1.0)
    fMaxExc(0.9)

    fInc(unknown)

    // SDK external annotation
    v.setAlpha(-0.5f)
    v.setAlpha(1.5f)
    v.setAlpha(0.5f)
}
