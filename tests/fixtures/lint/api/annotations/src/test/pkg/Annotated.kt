package test.pkg

import android.annotation.TargetApi
import android.os.Build
import androidx.annotation.RequiresApi

class Annotated {
    @RequiresApi(30)
    fun requires() {
        if (Build.VERSION.SDK_INT >= 26) println()
        if (Build.VERSION.SDK_INT >= 30) println()
        if (Build.VERSION.SDK_INT >= 31) println()
        if (Build.VERSION.SDK_INT < 28) println()
    }

    @TargetApi(Build.VERSION_CODES.P)
    fun target() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) println()
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) println()
    }

    @RequiresApi(api = Build.VERSION_CODES.Q)
    inner class Nested {
        fun f() {
            if (Build.VERSION.SDK_INT > 28) println()
            if (Build.VERSION.SDK_INT >= 30) {
                if (Build.VERSION.SDK_INT >= 29) println()
            }
        }
    }

    fun plain() {
        if (Build.VERSION.SDK_INT >= 26) println()
    }
}
