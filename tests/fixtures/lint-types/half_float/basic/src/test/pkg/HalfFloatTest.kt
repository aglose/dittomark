package test.pkg

import android.annotation.SuppressLint
import android.util.Half
import androidx.annotation.ColorInt
import androidx.annotation.Dimension
import androidx.annotation.HalfFloat
import androidx.annotation.Px
import androidx.annotation.StringRes

object R {
    object dimen {
        const val pad: Int = 1
    }
    object string {
        const val app_name: Int = 2
    }
    object color {
        const val red: Int = 3
    }
}

class HalfFloatTest {
    @HalfFloat
    fun getHalf(): Short = Half.toHalf(1.0f)

    @ColorInt
    fun getColor(): Int = 0xFFFF0000.toInt()

    @Px
    fun getPx(): Int = 10

    @Dimension(unit = Dimension.DP)
    fun getDp(): Int = 10

    @Dimension(unit = Dimension.SP)
    fun getSp(): Int = 10

    @Dimension
    fun getDimen(): Int = 10

    @StringRes
    fun getStringRes(): Int = R.string.app_name

    @HalfFloat
    val halfProp: Short = Half.toHalf(2.0f)

    fun acceptHalf(@HalfFloat h: Short) {}
    fun acceptHalfInt(@HalfFloat h: Int) {}
    fun acceptHalfReturnsInt(@HalfFloat h: Short): Int = 0
    fun acceptHalfReturnsShort(@HalfFloat h: Short): Short = h
    fun acceptInt(x: Int) {}

    fun testWrongTypes() {
        acceptHalfInt(getColor())
        acceptHalfInt(getPx())
        acceptHalfInt(getDimen())
        acceptHalfInt(getDp())
        acceptHalfInt(getSp())
        acceptHalfInt(getStringRes())
        acceptHalfInt(R.dimen.pad)
        acceptHalfInt(R.color.red)
        // Plain int/short OK:
        acceptHalf(0)
        acceptHalf(getHalf())
        acceptHalfInt(123)
    }

    fun testWidening(@HalfFloat param: Short) {
        val h1 = getHalf()
        val a = param + 1
        val b = param + 1.0f
        val c = param + 1.0
        val d = param + 1L
        val e = -param
        val f = getHalf() + 1
        val g = Half.toHalf(1.0f) + 1
        val eps = Half.EPSILON + 1
        val propAdd = halfProp + 1
        val toIntVal = param.toInt()
        val toFloatVal = param.toFloat()
        val toByteVal = param.toByte()
        val cmpEq = param == 0.toShort()
        val cmpLt = param < 10
        val castVal = param as Number
        val wrapped1 = Half.valueOf(param)
        val wrapped2 = Half(param)
        val halfToFloat = Half.toFloat(param)
        val halfAbs = Half.abs(param)
        val retInt = acceptHalfReturnsInt(param)
        val retShort = acceptHalfReturnsShort(param)
        acceptHalf(param)
        acceptHalf(Half.toHalf(1.0f))
        val copy: Short = param

        @Suppress("HalfFloat")
        val sup1 = param + 1

        @SuppressLint("HalfFloat")
        val sup2 = param + 1

        @Suppress("ResourceType")
        val sup3 = param + 1

        acceptInt(a + b.toInt() + c.toInt() + d.toInt() + e + f + g + eps + propAdd + toIntVal + toFloatVal.toInt() + toByteVal + retInt + retShort + halfAbs + copy + h1 + sup1 + sup2 + sup3 + halfToFloat.toInt())
        if (cmpEq || cmpLt || castVal == wrapped1 || wrapped1 == wrapped2) return
    }
}
