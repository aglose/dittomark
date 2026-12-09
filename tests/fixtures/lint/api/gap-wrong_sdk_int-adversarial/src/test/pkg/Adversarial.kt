package test.pkg

import android.annotation.SuppressLint
import android.os.Build
import android.os.Build.VERSION.SDK_INT
import test.pkg.other.*
import test.pkg.other.SMALL as BIGALIAS

val viaReceiver = 3_600_000
val inherited = 3_600_000
val shadowed = 3_600_000
val laterLocal = 30
val lambdaParam = 3_600_000
val BIGALIAS = 3_600_000
val big = 30
val LONGV: Long = 3_600_000
val NULLABLE: Int? = 3_600_000
val lazyV by lazy { 3_600_000 }
val plusV = +3_600_000
val castV = 3_600_000 as Int
val ifV = if (System.currentTimeMillis() > 0) 3_600_000 else 3_600_001

class Outer {
    val outerMember = 3_600_000

    class Nested {
        fun f() {
            if (SDK_INT >= outerMember) println()
        }
    }

    inner class Inner {
        fun f() {
            if (SDK_INT >= outerMember) println()
        }
    }
}

class Derived : Base() {
    fun f() {
        if (SDK_INT >= inherited) println()
    }
}

fun Holder.ext() {
    if (SDK_INT >= viaReceiver) println()
    if (SDK_INT >= big) println()
}

open class OpenMembers {
    open val openV = 3_600_000
    private val privateV = 3_600_000

    fun f() {
        if (SDK_INT >= openV) println()
        if (SDK_INT >= privateV) println()
    }
}

class Overrider : OpenMembers() {
    override val openV = 30

    fun g() {
        if (SDK_INT >= openV) println()
    }
}

object Obj {
    val objV = 3_600_000

    fun f() {
        if (SDK_INT >= objV) println()
    }
}

class Ctor(val ctorV: Int = 3_600_000) {
    fun f() {
        if (SDK_INT >= ctorV) println()
    }
}

class Adversarial {
    fun receivers(h: Holder) {
        with(h) {
            if (SDK_INT >= viaReceiver) println()
        }
        h.apply {
            if (SDK_INT >= viaReceiver) println()
        }
        h.let {
            if (SDK_INT >= viaReceiver) println()
        }
    }

    fun shadowing(shadowed: Int) {
        if (SDK_INT >= shadowed) println()
        listOf(1).forEach { lambdaParam ->
            if (SDK_INT >= lambdaParam) println()
        }
        for (lambdaParam in 1..2) {
            if (SDK_INT >= lambdaParam) println()
        }
        val (inherited, _) = Pair(30, 1)
        if (SDK_INT >= inherited) println()
        if (SDK_INT >= laterLocal) println()
        val laterLocal = 3_600_000
        if (SDK_INT >= laterLocal) println()
    }

    fun imports() {
        if (SDK_INT >= BIGALIAS) println()
        if (SDK_INT >= SMALL) println()
        if (SDK_INT >= FAR) println()
    }

    fun shapes() {
        if (SDK_INT >= (/* c */ 3_600_000)) println()
        if (SDK_INT >= (3_600_000 /* c */)) println()
        if (SDK_INT >= ( 3_600_000 )) println()
        if (SDK_INT >=
            3_600_000
        ) println()
        if (SDK_INT >= /* x */ 3_600_000) println()
        if (SDK_INT >= 3_600_000 // trailing
        ) println()
        if ((SDK_INT) >= 3_600_000) println()
        if (Build.VERSION.SDK_INT > 0x7FFFFFFF) println()
        if (SDK_INT >= 0b1101101110111010000000) println()
        if (SDK_INT === 3_600_000) println()
        if (SDK_INT >= 3_600_000.toInt()) println()
        if (SDK_INT >= +3_600_000) println()
        if (SDK_INT >= (null ?: 3_600_000)) println()
        if ((SDK_INT >= 3_600_000).not()) println()
        if (SDK_INT >= 3_600_000 as Int) println()
        if (android.os.Build.VERSION.SDK_INT >= 3_600_000) println()
        if (Build.VERSION.SDK_INT.compareTo(3_600_000) >= 0) println()
        when (SDK_INT) {
            3_600_000 -> println()
            else -> {}
        }
    }

    fun names() {
        if (SDK_INT >= LONGV) println()
        if (SDK_INT >= NULLABLE) println()
        if (SDK_INT >= lazyV) println()
        if (SDK_INT >= plusV) println()
        if (SDK_INT >= castV) println()
        if (SDK_INT >= ifV) println()
    }

    fun functions() {
        val anon = fun(): Boolean = SDK_INT >= 3_600_000
        val anonParam = fun(p: Int): Boolean = SDK_INT >= p
        fun local(): Boolean = SDK_INT >= 3_600_001
        val lam = { SDK_INT >= 3_600_002 }
        inlined { SDK_INT >= 3_600_003 }
        println(anon() || anonParam(1) || local() || lam())
    }

    private inline fun inlined(crossinline block: () -> Boolean) = block()

    @Suppress("WrongSdkInt")
    fun kotlinSuppressed() {
        if (SDK_INT >= 3_600_000) println()
    }

    @SuppressLint("ObsoleteSdkInt")
    fun otherSuppressed() {
        if (SDK_INT >= 3_600_000) println()
    }

    fun localShadow() {
        val SDK_INT = 5
        if (SDK_INT >= 3_600_000) println()
    }

    val prop: Boolean
        get() = SDK_INT >= 3_600_000

    val delegated by lazy { SDK_INT >= 3_600_000 }
}
