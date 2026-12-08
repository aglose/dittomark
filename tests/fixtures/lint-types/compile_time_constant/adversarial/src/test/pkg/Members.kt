package test.pkg

import com.google.errorprone.annotations.CompileTimeConstant
import kotlin.jvm.JvmField as JF

class Logger(@CompileTimeConstant val tag: String) {
    constructor(@CompileTimeConstant tag: String, n: Int) : this(tag)
}

class ParamTarget(@param:CompileTimeConstant val a: String, @property:CompileTimeConstant val b: String)

class Members(private val secret: String, val open: String) {
    val plain = "p"
    private val hidden = "h"
    val getter: String get() = "g"
    private val privGetter: String get() = "pg"
    var settable = "s"
        private set
    lateinit var late: String
    @JF val jf = "j"
    @Deprecated("d") val dep = "d"
    internal val inter = "i"
    protected val prot = "pr"

    fun use(other: Members) {
        lg(plain)
        lg(this.plain)
        lg(hidden)
        lg(this.hidden)
        lg(other.hidden)
        lg(getter)
        lg(privGetter)
        lg(settable)
        lg(late)
        lg(jf)
        lg(dep)
        lg(inter)
        lg(prot)
        lg(secret)
        lg(open)
        lg(other.plain)
        Logger(open)
        Logger("ok")
        Logger(open, 1)
        ParamTarget(open, open)
    }

    companion object {
        val compVal = "c"
        const val COMP = "k"
        fun cuse() {
            lg(compVal)
            lg(COMP)
            lg(Members.compVal)
        }
    }
}

open class Parent {
    open val v = "p"
}

object Child : Parent() {
    override val v = "c"
    fun f() {
        lg(v)
        lg(super.v)
    }
}

fun spread(arr: Array<String>, p: String) {
    logMany(*arr)
    logMany("a", *arr)
    logMany(p, "b")
}

fun logMany(@CompileTimeConstant vararg xs: String) {}
