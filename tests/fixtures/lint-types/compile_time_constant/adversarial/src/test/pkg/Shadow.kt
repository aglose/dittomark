package test.pkg

import com.google.errorprone.annotations.CompileTimeConstant as Ctc
import com.google.errorprone.annotations.*
import other.ann.otherLog
import other.ann.realLog
import other.ann.otherTop
import other.ann.otherVar

typealias CtcAlias = Ctc

fun aliased(@Ctc msg: String) {}
fun starred(@CompileTimeConstant msg: String) {}
fun viaTypealias(@CtcAlias msg: String) {}

fun shadowCalls(p: String, @Ctc good: String, @CtcAlias viaAlias: String) {
    aliased(p)
    starred(p)
    viaTypealias(p)
    otherLog(p)
    realLog(p)
    aliased(good)
    aliased(viaAlias)
    starred(otherTop)
    starred(otherVar)
    realLog(otherTop)
}

fun localShadow(p: String) {
    fun log(@Ctc m: String) {}
    log(p)
    val q = p
    log(q)
}

fun shadowedParam(p: String) {
    val p2 = "x"
    run {
        val p = "inner"
        aliased(p)
    }
    aliased(p2)
}
