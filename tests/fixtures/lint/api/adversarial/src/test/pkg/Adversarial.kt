package test.pkg

import android.os.Build
import android.os.Build.VERSION.SDK_INT

class Holder {
    val SDK_INT: Int = 5
    val level: Int = 3
}

class Shadows {
    fun localShadow() {
        val SDK_INT = 7
        if (SDK_INT >= 21) println()
    }

    fun paramShadow(SDK_INT: Int) {
        if (SDK_INT >= 21) println()
    }

    fun receiverShadow(h: Holder) {
        with(h) {
            if (SDK_INT >= 21) println()
        }
        h.run {
            if (SDK_INT < 23) println()
        }
    }

    fun lambdaParam() {
        listOf(1).forEach { SDK_INT ->
            if (SDK_INT >= 21) println()
        }
    }

    fun plain() {
        if (SDK_INT >= 21) println()
        listOf(1).forEach {
            if (SDK_INT >= 21) println()
        }
    }
}

class Member {
    val SDK_INT = 9
    fun m() {
        if (SDK_INT >= 21) println()
        if (Build.VERSION.SDK_INT >= 21) println()
    }
}

open class Base {
    val SDK_INT = 11
}

class Derived : Base() {
    fun m() {
        if (SDK_INT >= 21) println()
    }
}

object WithCompanion {
    fun m() {
        if (SDK_INT >= 21) println()
    }
}

class Comp {
    companion object {
        const val SDK_INT = 4
    }
    fun m() {
        if (SDK_INT >= 21) println()
    }
}

fun anon() {
    if (SDK_INT >= 30) {
        val o = object {
            val x = 1
            fun f() {
                if (SDK_INT >= 26) println()
            }
        }
        o.f()
    }
}

fun whenSubject() {
    when (val SDK_INT = 3) {
        else -> if (SDK_INT >= 21) println()
    }
    for (SDK_INT in 1..3) {
        if (SDK_INT >= 21) println()
    }
}

fun levels(h: Holder) {
    val local = 21
    if (SDK_INT >= local) println()
    with(h) {
        if (SDK_INT >= level) println()
    }
    val level = 22
    if (SDK_INT >= level) println()
}

fun elvis(x: Int?) {
    if ((x ?: SDK_INT) >= 21) println()
    if (SDK_INT >= 21 && x != null) println()
    if (x != null || SDK_INT >= 21) println()
}
