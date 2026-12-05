package test.pkg

import android.graphics.Paint
import androidx.annotation.IntRange

const val CONST_LOW = -5
const val CONST_OK = 50
const val CONST_HIGH = 300

fun setAlpha(@IntRange(from = 0, to = 255) alpha: Int) {}
fun setMinOnly(@IntRange(from = 10) x: Int) {}
fun setMaxOnly(@IntRange(to = 100) x: Int) {}
fun setLong(@IntRange(from = 0, to = 10) x: Long) {}
fun setNamed(a: Int, @IntRange(from = 1, to = 5) b: Int) {}

class CtorBox(@IntRange(from = 0, to = 10) val x: Int)

open class Base {
    open fun inherited(@IntRange(from = 0, to = 100) v: Int) {}
}
class Sub : Base() {
    override fun inherited(v: Int) {}
}

fun testIntRange(unknown: Int, paint: Paint) {
    // Out of range
    setAlpha(-1)
    setAlpha(256)
    setAlpha(0x100)
    setAlpha(1_000)
    // In range boundaries
    setAlpha(0)
    setAlpha(255)
    setAlpha(+0)
    // Min only / max only
    setMinOnly(9)
    setMinOnly(10)
    setMaxOnly(101)
    setMaxOnly(100)
    // Long literals
    setLong(-1L)
    setLong(11L)
    setLong(10L)
    // Named arguments
    setNamed(b = 0, a = 1)
    setNamed(b = 6, a = 1)
    setNamed(b = 3, a = 1)
    // Constructor
    CtorBox(-1)
    CtorBox(11)
    CtorBox(5)
    // Inherited annotation
    Sub().inherited(-1)
    Sub().inherited(101)
    Sub().inherited(50)
    // Constants
    setAlpha(CONST_LOW)
    setAlpha(CONST_OK)
    setAlpha(CONST_HIGH)
    // Unknown variable (no finding)
    setAlpha(unknown)
    // SDK external annotation
    paint.setAlpha(-1)
    paint.setAlpha(256)
    paint.setAlpha(128)
}
