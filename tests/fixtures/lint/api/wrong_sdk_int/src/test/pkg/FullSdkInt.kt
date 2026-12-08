package test.pkg

import android.annotation.SuppressLint
import android.os.Build
import android.os.Build.VERSION.SDK_INT

const val FULL = 3_600_001
const val PLAIN = 30
val nonConst = 3_600_000
val CHAIN = FULL
val R = 3_600_000
var mutable = 3_600_000
val withGetter: Int get() = 3_600_000

class FullSdkInt {
    val member = 3_600_000

    companion object {
        const val COMP = 3_600_000
    }

    fun literals(x: Int) {
        if (Build.VERSION.SDK_INT >= 3_600_000) println()
        if (SDK_INT < 3600001) println()
        if (SDK_INT >= 0x36EE80) println()
        if (SDK_INT >= ((3_600_000))) println()
        if (SDK_INT != 3_600_000) println()
        if (SDK_INT >= 2147483646) println()
        if (SDK_INT >= 21 && SDK_INT >= 3_600_000) println()
        if (!(SDK_INT >= 3_600_000)) println()
        if (SDK_INT >= 3_600_000 == true) println()
        val b = SDK_INT >= 3_600_000
        when {
            SDK_INT >= 3_600_000 -> println()
            else -> {}
        }
    }

    fun names(p: Int) {
        val local = 3_600_000
        var localVar = 3_600_000
        if (SDK_INT == FULL) println()
        if (SDK_INT >= (FULL)) println()
        if (SDK_INT >= nonConst) println()
        if (SDK_INT >= local) println()
        if (SDK_INT >= member) println()
        if (SDK_INT >= COMP) println()
        if (SDK_INT >= CHAIN) println()
        if (SDK_INT >= R) println()
        if (SDK_INT >= PLAIN) println()
        if (SDK_INT >= localVar) println()
        if (SDK_INT >= mutable) println()
        if (SDK_INT >= withGetter) println()
        if (SDK_INT >= p) println()
    }

    fun silent(x: Int) {
        if (3_600_000 <= SDK_INT) println()
        if (SDK_INT >= 3_500_000 + 100_000) println()
        if (SDK_INT >= Int.MAX_VALUE) println()
        if (SDK_INT >= 2147483647) println()
        if (SDK_INT >= -3_600_000) println()
        if (SDK_INT in 3_600_000..3_700_000) println()
        if (SDK_INT >= 3_600_000L) println()
        if (SDK_INT >= x) println()
        if (SDK_INT >= 10 || x > 3_600_000) println()
        if (SDK_INT + 0 >= 3_600_000) println()
        if (SDK_INT >= 36) println()
        if (x >= 3_600_000) println()
    }

    @SuppressLint("WrongSdkInt")
    fun suppressed() {
        if (SDK_INT >= 3_600_000) println()
    }
}
