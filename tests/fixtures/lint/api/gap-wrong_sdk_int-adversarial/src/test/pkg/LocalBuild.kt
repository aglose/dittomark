package test.pkg

class Build {
    object VERSION {
        val SDK_INT = 0
    }
}

fun localBuild() {
    if (Build.VERSION.SDK_INT >= 3_600_000) println()
}

@Suppress("WrongSdkInt")
fun fileSuppressed() {
    if (android.os.Build.VERSION.SDK_INT >= 3_600_000) println()
}
