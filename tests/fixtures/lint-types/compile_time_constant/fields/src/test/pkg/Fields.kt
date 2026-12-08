package test.pkg

import com.google.errorprone.annotations.CompileTimeConstant

@CompileTimeConstant val topPublic = "a"
@CompileTimeConstant private val topPrivate = "b"
@CompileTimeConstant var topVar = "c"
@CompileTimeConstant private var topPrivateVar = "d"
@CompileTimeConstant @JvmField val topJvm = "e"
@CompileTimeConstant const val TOP_CONST = "f"
@field:CompileTimeConstant val topFieldTarget = "g"
@JvmField @CompileTimeConstant var topJvmVar = "h"

class Holder(
    @CompileTimeConstant val ctorVal: String,
    @CompileTimeConstant private val ctorPrivate: String,
    @CompileTimeConstant var ctorVar: String,
    @field:CompileTimeConstant val ctorField: String,
    @field:CompileTimeConstant private val ctorFieldPrivate: String,
    @CompileTimeConstant @JvmField val ctorJvm: String,
    @CompileTimeConstant plain: String,
    val unannotated: String,
) {
    @CompileTimeConstant val memberVal = "m"
    @CompileTimeConstant
    internal val memberInternal = "i"
    @CompileTimeConstant protected val memberProtected = "p"
    @CompileTimeConstant private var memberPrivateVar = "v"
    val noAnn = "n"

    fun log(@CompileTimeConstant msg: String) {}
    fun refs() {
        val r = ::log
        val s = this::log
    }

    companion object {
        @CompileTimeConstant val companionVal = "c"
        @CompileTimeConstant @JvmStatic val companionStatic = "s"
    }
}

object Obj {
    @CompileTimeConstant val objVal = "o"
    @CompileTimeConstant private val objPrivate = "q"
}

fun plain(@CompileTimeConstant x: String) {}

fun localUse(arg: String) {
    @CompileTimeConstant val local = "l"
    val ref = ::plain
    listOf("a").forEach(::plain)
    Holder.Companion
}
