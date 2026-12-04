package app.pkg
import android.os.PowerManager

var TOPVAR = "topvar"
val WITHGET: String get() = "withget"
private val PRIV = "priv"
const val NUM = 5
val CHAIN = PRIV
val WITHDEFAULTGET: String = "defaultget"
    get

class A(private val pm: PowerManager, val ctorProp: String = "ctor", var ctorVar: String = "ctorvar") {
    val member = "member"
    var memberVar = "membervar"
    private val memberGet: String get() = "x"
    fun f(param: String = "param") {
        pm.newWakeLock(1, TOPVAR)
        pm.newWakeLock(1, WITHGET)
        pm.newWakeLock(1, PRIV)
        pm.newWakeLock(1, "$NUM")
        pm.newWakeLock(1, CHAIN)
        pm.newWakeLock(1, WITHDEFAULTGET)
        pm.newWakeLock(1, member)
        pm.newWakeLock(1, memberVar)
        pm.newWakeLock(1, memberGet)
        pm.newWakeLock(1, ctorProp)
        pm.newWakeLock(1, ctorVar)
        pm.newWakeLock(1, param)
        val lv = "lv"
        pm.newWakeLock(1, lv)
        pm.newWakeLock(1, "${1 + 2}")
        pm.newWakeLock(1, "${'c'}")
        pm.newWakeLock(1, "q\"\$\\")
        pm.newWakeLock(1, "\u0041\u00e9")
        pm.newWakeLock(1, ("paren"))
        pm.newWakeLock(1, "x" + javaClass.simpleName)
        pm.newWakeLock(1, "a" + "b" + PRIV + ":")
        pm.newWakeLock(1, "${PRIV}${CC}")
        pm.newWakeLock(1, "$PRIV")
        pm.newWakeLock(1, CC)
        pm.newWakeLock(1, """raw""")
        pm.newWakeLock(1, """*raw*""")
        listOf(1).forEach { it -> pm.newWakeLock(1, "$it") }
        listOf("s").forEach { param -> pm.newWakeLock(1, param) }
        for (member in listOf("m")) pm.newWakeLock(1, member)
    }
    companion object { const val CC = "cc" }
}

fun top(pm: PowerManager, tag: String = "deflt") {
    pm.newWakeLock(1, tag)
    pm.newWakeLock(1, PRIV + "*")
    pm.newWakeLock(1, "*" + PRIV + "*")
}
