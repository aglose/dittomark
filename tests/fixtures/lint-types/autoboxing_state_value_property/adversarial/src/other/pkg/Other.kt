package other.pkg

class MutableIntState(var value: Int) {
    var intValue: Int = value
}

interface IntState {
    val value: Int
}

object Obj : androidx.compose.runtime.IntState {
    override val intValue: Int get() = 7
}

class WithCompanion {
    companion object : androidx.compose.runtime.MutableIntState {
        override var intValue: Int = 0
    }
}
