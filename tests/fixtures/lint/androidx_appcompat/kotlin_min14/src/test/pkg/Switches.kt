package test.pkg

import android.content.Context
import android.widget.*

class SwitchHolder(
    /** doc */
    val sw: Switch,
    other: Switch,
    private val hidden: Switch?,
) {
    /** Doc. */
    @Volatile
    private var a: Switch? = null
    internal lateinit var b: Switch
    @JvmField var e: Switch? = null
    open val f: Switch? = null
    var h: Switch? = null
    val fq: android.widget.Switch? = null
    val made = Switch(null)
    var made2 = android.widget.Switch(null)
    val g: Switch get() = TODO()

    constructor(s: Switch) : this(s, s, null)

    fun f(@Suppress("y") p: Switch, vararg many: Switch, cb: (Switch) -> Unit) {
        @Suppress("z") val local: Switch? = null
        lateinit var l: Switch
        val l2 = { s: Switch -> s }
        for (s: Switch in listOf(sw)) {}
        val tv: TextView? = null
    }

    companion object {
        lateinit var cm: Switch
    }
}

class S2 : Switch {
    constructor(c: Context) : super(c)
}

class S3(c: Context) : Switch(c), Runnable {
    override fun run() {}
}

val top: Switch? = null

private var topPrivate: Switch? = null

object O {
    var ov: Switch? = null
}

interface I {
    val iv: Switch
}

fun anon(context: Context) {
    val o: Any = object : Switch(context) {}
}
