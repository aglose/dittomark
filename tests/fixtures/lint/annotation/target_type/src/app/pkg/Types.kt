package app.pkg

import androidx.annotation.*

abstract class T {
    @ColorInt fun t1(): String = ""
    @ColorInt fun t2(): Int = 0
    @ColorInt fun t3(): Int? = 0
    @ColorInt fun t4(): Boolean = true
    @ColorInt fun t5() {}
    @ColorInt fun t6(): IntArray = intArrayOf()
    @ColorInt fun t7(): BooleanArray = booleanArrayOf()
    @ColorInt fun t10() = ""
    @DrawableRes fun t11(): Float = 1f
    @Px fun t12(): String = ""
    @Dimension fun t13(): Boolean = true
    @HalfFloat fun t14(): Int = 1
    @HalfFloat fun t15(): Short = 1
    @GravityInt fun t16(): Byte = 1
    @ColorInt fun t17(): Long? = 1
    @ColorInt fun t18(): Any = 1
    @ColorInt fun t19(): Array<String> = arrayOf()
    @ColorInt fun t20(): String? = ""
    @ColorInt fun t21(): Array<Int> = arrayOf()
    @ColorInt fun t22(): Array<IntArray> = arrayOf()
    @ColorInt fun t23(): kotlin.String = ""
    @ColorInt fun t24(): Char? = 'c'
    @StringRes fun t25(): Long = 1
    @ColorInt abstract fun t26()
    @ColorInt fun t27() = 1.0
    @ColorInt fun t28() = -1
    @ColorInt fun t29() = 'x'
    @ColorInt fun t30() = null
    @Dimension fun t31(): Double = 1.0
    @HalfFloat fun t32(): Short? = 1
    @HalfFloat fun t33(): Long = 1
    @IntRange(from = 0) fun t34(): String = ""
    @FloatRange(from = 0.0) fun t35(): Int = 1
    @ColorInt suspend fun t36(): Int = 1
    @ColorInt val p1: String = ""
    @ColorInt val p2 = ""
    @ColorInt var p3: String = ""
    @get:ColorInt val p4: String = ""
    @ColorInt lateinit var p5: String
    @set:ColorInt var p6: Int = 0
    @ColorInt val p7 = 1L
    @ColorInt val p8 = true
    @ColorInt val p9 = 10000000000
    @ColorInt val p10 = "a$p7"
    @ColorInt val p11 = 0xFFFFFFFF
    @ColorInt val p12 = 1.5f
    @ColorInt val p13: String get() = ""
    var p15: String = ""
        @ColorInt get
    var p16: Int = 0
        @ColorInt set
    @ColorInt constructor()
    fun params(@ColorInt a: String, @ColorInt vararg b: String, @ColorInt c: Char, @ColorInt vararg d: Int) {
        @ColorInt val l1: String = ""
        @ColorInt val l2 = ""
        @ColorInt val l3 = 1
        val lam = { @ColorInt x: String -> x }
    }
    fun more(@ColorInt vararg e: Long?, @DrawableRes f: Array<String>, @ColorInt g: String = "") {}
}
interface Q { @ColorInt fun q(): String }
object O { @ColorInt const val S = "s" }
@ColorInt val top: Boolean = false
