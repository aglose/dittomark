package test.pkg

import android.os.Build.VERSION.SDK_INT

object Levels {
    const val OBJ = 3_600_000
}

class Gaps {
    fun gaps() {
        // A constant past a qualifier, or declared in another file.
        if (SDK_INT >= Levels.OBJ) println()
        if (SDK_INT >= OTHER_FILE) println()
        // lint reads 100001 as the full SDK int of API 1.1; ObsoleteSdkInt then finds these
        // always (never) true, which greenlight does not decide.
        if (SDK_INT > 100_001) println()
        if (SDK_INT <= 100_001) println()
        if (SDK_INT >= 100_000) println()
    }
}
