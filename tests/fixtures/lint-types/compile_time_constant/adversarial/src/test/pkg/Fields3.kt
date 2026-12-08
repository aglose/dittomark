package test.pkg

import com.google.errorprone.annotations.CompileTimeConstant
import com.google.errorprone.annotations.CompileTimeConstant as Ctc2
import kotlin.jvm.JvmField as JF

typealias CtcT = CompileTimeConstant

private class PrivateHolder {
    @CompileTimeConstant val a = "a"
}

enum class En {
    X;
    @CompileTimeConstant val e = "e"
}

interface WithCompanion {
    companion object {
        @CompileTimeConstant val ic = "ic"
    }
}

val anon = object {
    @CompileTimeConstant val inAnon = "an"
}

class Suppressed {
    @Suppress("CompileTimeConstant")
    @CompileTimeConstant val s = "s"
    @CompileTimeConstant @JF val jfAlias = "j"
    @Ctc2 var aliasVar = "v"
    @CtcT val viaTypealias = "t"
    @other.ann.CompileTimeConstant val otherAnn = "o"
    @CompileTimeConstant val typed: String = "x"
    @CompileTimeConstant
    // comment between
    val commented = "c"
    @CompileTimeConstant /* inline */ val inlineComment = "c"
    @get:JvmName("x") @CompileTimeConstant val withGet = "w"
    @CompileTimeConstant val lazyish by lazy { "z" }
    @CompileTimeConstant val nullable: String? = null
    @CompileTimeConstant val num = 1
}

class CtorProps(
    @Ctc2 val aliasCtor: String,
    @CtcT val typealiasCtor: String,
    @field:Ctc2 val fieldAlias: String,
    @other.ann.CompileTimeConstant val otherCtor: String,
    @param:CompileTimeConstant val paramTarget: String,
    @Suppress("CompileTimeConstant") @CompileTimeConstant val suppressedCtor: String,
    @CompileTimeConstant override val overridden: String,
) : HasOverridden

interface HasOverridden {
    val overridden: String
}

data class DataCtor(@CompileTimeConstant val d: String)

fun localClass() {
    class Local(@CompileTimeConstant val l: String) {
        @CompileTimeConstant val m = "m"
    }
}
