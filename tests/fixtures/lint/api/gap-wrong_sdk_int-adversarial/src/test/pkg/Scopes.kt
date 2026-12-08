@file:Suppress("UNUSED_VARIABLE")

package test.pkg

import android.os.Build.VERSION.SDK_INT as API
import android.os.Build.VERSION as V
import android.os.Build
import test.pkg.Fake.SDK_INT

const val TOP = 3_600_000

object Fake {
    val SDK_INT = 1
}

class Scopes {
    val scopeMember = 3_600_000
    val scopeSmall = 30

    companion object {
        val compSmall = 30

        fun fromCompanion() {
            if (Build.VERSION.SDK_INT >= scopeMember) println()
            if (Build.VERSION.SDK_INT >= compSmall) println()
        }
    }

    object NestedObj {
        fun f() {
            if (Build.VERSION.SDK_INT >= scopeMember) println()
        }
    }

    fun local() {
        class Local {
            fun g() {
                if (Build.VERSION.SDK_INT >= scopeMember) println()
            }
        }
        val anon = object {
            fun g() {
                if (Build.VERSION.SDK_INT >= scopeMember) println()
            }
        }
        Local().g()
        anon.g()
    }

    fun imported() {
        // `SDK_INT` is Fake's here.
        if (SDK_INT >= 3_600_000) println()
        if (Fake.SDK_INT >= 3_600_000) println()
        if (API >= 3_600_000) println()
        if (V.SDK_INT >= 3_600_000) println()
        if (Build.VERSION.SDK_INT_FULL >= 3_600_000) println()
        if (Build.VERSION.SDK_INT >= 3_600_000 && Build.VERSION.SDK_INT >= TOP) println()
        println("${Build.VERSION.SDK_INT >= 3_600_001}")
        //noinspection WrongSdkInt
        if (Build.VERSION.SDK_INT >= 3_600_002) println()
        if (Build.VERSION.SDK_INT >= scopeSmall) println()
    }
}
