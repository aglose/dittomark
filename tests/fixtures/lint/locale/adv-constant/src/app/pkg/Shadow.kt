package app.pkg

import java.util.Locale

object Holder {
    object Locale {
        fun getDefault() = 1
    }
    val shadowed = Locale.getDefault()
    val outer = java.util.Locale.getDefault()
}

class WithCompanion {
    companion object {
        class Locale { companion object { fun getDefault() = 2 } }
        val nested = Locale.getDefault()
    }
}

fun getDefault() = 3

object UsesLocalFun {
    val v = getDefault()
}
