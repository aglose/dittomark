package test.pkg

import android.content.Context
import android.content.SharedPreferences
import android.graphics.Color
import android.net.Uri

typealias MaybeString = String?

val top: String = "https://top"
val shadowed: String = "https://shadowed"

class Holder {
    val s: String? = null
    val shadowed: String? = null
}

open class Base {
    val inherited: String? = null
}

val inherited: String = "x"

class Receivers(private val member: String) {
    val memberNullable: String? = null

    fun localVsReceiver(h: Holder) {
        val s = "x"
        with(h) { Uri.parse(s) }
        with(h) { Uri.parse(shadowed) }
        listOf(1).forEach { Uri.parse(member) }
        listOf(1).map { Uri.parse(top) }
    }

    fun thisMember() {
        val memberNullable = "local"
        Uri.parse(this.memberNullable)
        Uri.parse(memberNullable)
    }

    fun aliasAndGeneric(a: MaybeString, b: String) {
        Uri.parse(a)
        Uri.parse(b)
    }

    fun <T : String?> generic(t: T) {
        Uri.parse(t)
    }

    fun whenSubject(maybe: String?) {
        val c = "#ffffff"
        when (val c = maybe) {
            null -> {}
            else -> Color.parseColor(c)
        }
    }

    fun lambdaDestructuring(pairs: List<Pair<String?, Int>>) {
        val first = "#000000"
        pairs.forEach { (first, n) -> Color.parseColor(first) }
    }

    fun ext() {
        "#123456".run { Color.parseColor(this) }
    }
}

class Derived : Base() {
    fun go() {
        Uri.parse(inherited)
    }
}

fun String.extension() {
    Uri.parse(length.toString())
    Uri.parse(this)
}

class Prefs(private val context: Context, private val prefs: SharedPreferences) {
    fun expressionBody() = prefs.edit().putInt("a", 1).apply()

    fun inWhen(x: Int) {
        when (x) {
            1 -> prefs.edit().putInt("a", 1).apply()
            else -> {
                prefs.edit().putInt("b", 2).apply()
            }
        }
    }

    fun inIf(flag: Boolean) {
        if (flag) prefs.edit().putInt("a", 1).apply()
    }

    fun safe(p: SharedPreferences?) {
        p?.edit()?.putInt("a", 1)?.apply()
    }

    fun withScope() {
        with(prefs.edit()) {
            putInt("a", 1)
            apply()
        }
    }

    fun lambdaScoped() {
        listOf(1).forEach { prefs.edit().putInt("x", it).apply() }
        Runnable { prefs.edit().putInt("y", 1).apply() }.run()
    }

    fun applyThenApply() {
        prefs.edit().apply { putInt("a", 1) }.apply()
    }

    fun applyNoClose() {
        prefs.edit().apply {
            putInt("a", 1)
            apply()
        }
    }

    fun runScoped() {
        prefs.edit().run {
            putInt("a", 1)
            apply()
        }
    }

    fun letScoped() {
        prefs.edit().let {
            it.putInt("a", 1)
            it.apply()
        }
    }

    fun variableInIf(flag: Boolean) {
        val e = prefs.edit()
        e.putInt("a", 1)
        if (flag) {
            e.apply()
        }
    }

    fun twoCloses() {
        val e = prefs.edit()
        e.putInt("a", 1)
        e.apply()
        e.commit()
    }

    fun getSp() {
        context.getSharedPreferences("n", 0).edit().putInt("a", 1).apply()
    }
}
