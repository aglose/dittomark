package app.pkg

import androidx.annotation.*

abstract class U {
    @CheckResult fun cr1() {}
    @CheckResult fun cr2(): Unit {}
    @CheckResult fun cr4(): Int = 1
    @CheckResult suspend fun cr5() {}
    @CheckResult fun cr6(): kotlin.Unit {}
    @CheckResult constructor()
    @CheckResult fun cr7(): Unit? = null
    @CheckResult fun cr8(): Nothing = throw Exception()
    @get:CheckResult val crp: Unit = Unit
    @set:CheckResult var crs: Int = 0
    @CheckResult abstract fun cr9()
    @CheckResult override fun toString(): String = ""
    @CheckResult fun cr10() = 1

    @FloatRange(from = 10.0, to = 5.0) fun r3(): Float = 1f
    @FloatRange(from = 1.0, to = 5.0) fun r3b(): Double = 1.0
    @FloatRange(from = 10.0) fun r3c(): Double = 1.0
    @Size(min = 10, max = 5) fun s1(): IntArray = intArrayOf()
    @Size(multiple = 0) fun s2(): IntArray = intArrayOf()
    @Size(-1) fun s3(): IntArray = intArrayOf()
    @Size(min = -1) fun s4(): IntArray = intArrayOf()
    @Size(3) fun s5(): IntArray = intArrayOf()
    @Size(min = 1, max = 3, multiple = 2) fun s6(): IntArray = intArrayOf()
    @Size(value = -2, min = -3) fun s7(): IntArray = intArrayOf()

    @RequiresApi fun ra1() {}
    @RequiresApi() fun ra2() {}
    @RequiresApi(api = 21) fun ra3() {}
    @RequiresApi(21) fun ra4() {}
    @EmptySuper fun es1() {}
    @EmptySuper open fun es2() {}
    @EmptySuper abstract fun es3()
    @EmptySuper private fun es4() {}
    @EmptySuper override fun hashCode(): Int = 1
    @EmptySuper final override fun equals(other: Any?): Boolean = true
    @ReturnThis fun rt1(): Int = 1
    @ReturnThis fun rt2() {}
    @ReturnThis fun rt3(): U = this
    @ReturnThis fun rt4(): Int? = 1
    @ReturnThis abstract fun rt5()
    @ReturnThis suspend fun rt6(): Int = 1
    @ReturnThis fun rt7(): Boolean = true
    @RequiresApi val noField: Int get() = 1
    @RequiresApi abstract val abs: Int
    @RequiresApi val withField: Int = 1
    @RequiresPermission(anyOf = ["a", "b"]) fun rp1() {}
    @RequiresPermission(allOf = arrayOf("a")) fun rp2() {}
    @RequiresPermission(value = "") fun rp3() {}
    @RequiresPermission(conditional = true) fun rp4() {}
    @get:RequiresPermission val rp5: Int = 1
    @RequiresPermission constructor(x: Int)
    @RequiresPermission(android.Manifest.permission.CAMERA, anyOf = ["a"]) fun rp6() {}
    @RequiresPermission("a") fun rp7() {}
    @RequiresPermission(anyOf = []) fun rp8() {}
    @RequiresPermission(allOf = ["a"], anyOf = ["b"]) fun rp9() {}
    @RequiresPermission fun rp10() {}
    fun local() {
        @RequiresApi val x = 1
        @RequiresApi fun lf() {}
        @RequiresApi println()
    }
}
interface Q {
    @EmptySuper fun e1() {}
    @EmptySuper fun e2()
    @CheckResult fun c1()
    @ReturnThis fun r1(): Int
}
object O { @EmptySuper fun e3() {} }
@EmptySuper fun e5() {}
open class OC { @EmptySuper fun e6() {} }
enum class En {
    @RequiresApi A { },
    @RequiresApi B;
}
@RestrictTo fun rto1() {}
@RestrictTo(RestrictTo.Scope.SUBCLASSES) class Rto2
@RestrictTo(RestrictTo.Scope.SUBCLASSES) fun rto3() {}
@RestrictTo(RestrictTo.Scope.SUBCLASSES) object Ob
@RestrictTo(RestrictTo.Scope.LIBRARY, RestrictTo.Scope.SUBCLASSES) class Mul
@RestrictTo(value = [RestrictTo.Scope.LIBRARY]) class Lib
@RestrictTo() class Empty
@VisibleForTesting class Vft
class W(@RestrictTo(RestrictTo.Scope.LIBRARY) var a: Int, @VisibleForTesting(otherwise = VisibleForTesting.PRIVATE) val b: Int,
        @param:VisibleForTesting val c: Int, @get:VisibleForTesting val d: Int, @VisibleForTesting private val e: Int,
        @VisibleForTesting f: Int, @field:VisibleForTesting val g: Int, @RestrictTo val h: Int)
data class DD(@VisibleForTesting val x: Int, @param:VisibleForTesting var y: Int) {
    @RestrictTo(RestrictTo.Scope.SUBCLASSES) companion object
}
@java.lang.annotation.Target(java.lang.annotation.ElementType.METHOD) annotation class JT
@java.lang.annotation.Target(java.lang.annotation.ElementType.METHOD) @Target(AnnotationTarget.FUNCTION) annotation class JT2
