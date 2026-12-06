package test.pkg

import android.graphics.Paint
import android.util.Half
import androidx.annotation.ColorInt
import androidx.annotation.HalfFloat
import androidx.annotation.Px

open class HalfBase {
    @HalfFloat
    open fun inheritedHalf(): Short = Half.toHalf(1.0f)

    open fun acceptInherited(@HalfFloat h: Short) {}
}

class HalfSub : HalfBase() {
    override fun inheritedHalf(): Short = Half.toHalf(2.0f)
    override fun acceptInherited(h: Short) {}
}

class HalfEdges {
    @ColorInt
    fun getColor(): Int = 0xFF0000

    @Px
    fun getPx(): Int = 12

    @HalfFloat
    var halfField: Int = 0

    fun acceptHalfInt(@HalfFloat h: Int) {}

    fun testEdges(sub: HalfSub, paint: Paint, cond: Boolean) {
        // Inherited @HalfFloat on overridden method:
        val a = sub.inheritedHalf() + 1
        // Inherited @HalfFloat on overridden parameter:
        sub.acceptInherited(0)
        // Java void method (`Paint.setFlags(int)`): void stops widening loop!
        paint.setFlags(sub.inheritedHalf().toInt())
        // Assignment to `@HalfFloat` member property:
        halfField = getColor()
        halfField = getPx()
        // `if` expression passed to `@HalfFloat` (lint calls checkColor, not HalfFloat):
        acceptHalfInt(if (cond) getColor() else getPx())
        if (a > 0) return
    }
}
