@file:TargetApi(21)
package app.pkg

import android.annotation.TargetApi
import android.annotation.TargetApi as TA

class C {
    @TargetApi(21) @JvmName("renamed") fun jvmNamed() {}
    @set:TargetApi(21) var settable: Int = 0
    @field:TargetApi(21) val fielded: Int = 0
    @get:TargetApi(21) val isOk: Boolean = true
    @set:TargetApi(21) var isOn: Boolean = true
    @get:TargetApi(21) val `weird name`: Int = 0
    @get:TargetApi(21) val issue: Int = 0
    val getterAnnotated: Int
        @TargetApi(21) get() = 1
    var setterAnnotated: Int = 0
        @TargetApi(21) set(@TargetApi(22) value) { field = value }
    @TargetApi(21) internal val internalProp: Int = 0
    @TargetApi(21) fun String.ext() {}
    @TargetApi(21) private fun privFun() {}
    @TargetApi(21) suspend fun suspendFun() {}
    @get:TargetApi(21) private val privGet: Int = 0
    fun body() {
        val l = { @TargetApi(21) x: Int -> x }
        try {} catch (@TargetApi(21) e: Exception) {}
        for (@TargetApi(21) i in 0..1) {}
        val o = @TargetApi(21) object : Runnable { override fun run() {} }
        @TargetApi(21) class Local
        val ll = fun(@TargetApi(21) y: Int) = y
        @TargetApi(21) println()
        when (@TargetApi(21) val s = 1) { else -> {} }
    }
    @TA(30) fun aliased() {}
    @TargetApi(21) @Deprecated("x") fun twoAnn() {}
    @Deprecated("x") @TargetApi(21) fun twoAnn2() {}
    @TargetApi(/* c */ 21) fun commented() {}
    @TargetApi(21,) fun trailing() {}
    @TargetApi(
        21
    )
    fun multi() {}
}

@TargetApi(21) typealias Alias = String

interface J {
    @TargetApi(21) val abstractInInterface: Int
    @TargetApi(21) fun inInterface()
}
abstract class K {
    @TargetApi(21) abstract val abstractProp: Int
    @TargetApi(21) val customGetter: Int get() = 1
    @TargetApi(21) var customField: Int = 0
        get() = field
    @TargetApi(21) val usesField: Int get() = field
    @TargetApi(21) lateinit var late: String
    @TargetApi(21) val lazyProp by lazy { 1 }
    @TargetApi(21) val String.extProp: Int get() = 1
    @TargetApi(21) open fun openFun() {}
}
object Obj {
    @TargetApi(21) const val CONST = 1
    @TargetApi(21) @JvmStatic fun stat() {}
    @TargetApi(21) @JvmField val jf = 1
}
class D(@TargetApi(21) x: Int, @param:TargetApi(21) val y: Int, @field:TargetApi(21) val w: Int, @get:TargetApi(21) val v: Int) {
    @TargetApi(21) init {}
}
data class DD(@TargetApi(21) val a: Int, @field:TargetApi(21) val b: Int, @get:TargetApi(21) val c: Int)
@TargetApi(21) annotation class Ann
@TargetApi(21) data class Data(val a: Int)
@TargetApi(21) sealed class Sealed
@TargetApi(21) fun interface FI { fun f() }
@JvmInline @TargetApi(21) value class VC(val a: Int)
enum class En(val x: Int) {
    @TargetApi(21) A(1) { },
    @TargetApi(21) B(2);
}
class Jn {
    @get:JvmName("fetchIt") @get:TargetApi(21) val jn: Int = 0
    val jn2: Int
        @JvmName("fetch2") @TargetApi(21) get() = 1
    @set:JvmName("store") @set:TargetApi(21) var jn3: Int = 0
    @TargetApi(21) @kotlin.jvm.JvmName("qualified") fun jn4() {}
}
