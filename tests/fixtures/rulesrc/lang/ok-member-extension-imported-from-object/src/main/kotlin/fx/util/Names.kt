package fx.util

object Names {
    fun String.isShouty(): Boolean = all { it.isUpperCase() }
}

class Holder {
    companion object {
        fun String.isQuiet(): Boolean = all { it.isLowerCase() }
    }
}
