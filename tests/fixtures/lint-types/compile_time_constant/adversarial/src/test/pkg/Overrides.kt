package test.pkg

import com.google.errorprone.annotations.CompileTimeConstant

fun topP(@CompileTimeConstant s: String) {}

class OwnP {
    fun log(@CompileTimeConstant msg: String) {}
    fun a(q: String) {
        log(q)
        this.log(q)
        topP(q)
    }
    inner class I {
        fun b(q: String) {
            log(q)
        }
    }
    companion object {
        fun st(@CompileTimeConstant m: String) {}
        fun c(q: String) {
            st(q)
        }
    }
    fun d(q: String) {
        st(q)
        OwnP().log(q)
    }
}

open class OverP {
    open fun log(@CompileTimeConstant msg: String) {}
    fun fromBase(q: String) {
        log(q)
    }
}

class OverP2 : OverP() {
    override fun log(@CompileTimeConstant msg: String) {}
    fun other(q: String) {
        log(q)
        this.log(q)
    }
}

class OverP3 : OverP() {
    fun other(q: String) {
        log(q)
    }
}

fun outsideP(q: String, o: OwnP, o2: OverP2) {
    o.log(q)
    o2.log(q)
    topP(q)
}

fun topCallerP(q: String) {
    topP(q)
}
