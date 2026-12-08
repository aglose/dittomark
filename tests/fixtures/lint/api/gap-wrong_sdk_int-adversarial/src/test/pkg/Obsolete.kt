package test.pkg

import android.os.Build.VERSION.SDK_INT
import androidx.annotation.RequiresApi

class Obsolete {
    fun nested() {
        if (SDK_INT >= 3_600_000) {
            if (SDK_INT >= 30) println()
            if (SDK_INT >= 36) println()
            if (SDK_INT >= 37) println()
        }
        if (SDK_INT < 3_500_000) {
            if (SDK_INT >= 35) println()
            if (SDK_INT < 36) println()
        }
        if (SDK_INT in 30..3_600_000) println()
        if (SDK_INT > 100_000 && SDK_INT >= 30) println()
    }

    @RequiresApi(3_600_000)
    fun annotated() {
        if (SDK_INT >= 30) println()
        if (SDK_INT >= 3_600_000) println()
    }
}
