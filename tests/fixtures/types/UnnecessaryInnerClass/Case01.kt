package case01

open class BaseOuter {
    fun baseFun() {}
}

class Outer : BaseOuter() {
    val outerProp: Int = 1
    fun outerFun() {}

    inner class Unnecessary {
        fun f() = 1
    }

    inner class UsesProp {
        fun f() = outerProp
    }

    inner class UsesInherited {
        fun f() = baseFun()
    }

    inner class UsesThisOuter {
        fun f() = this@Outer.outerProp
    }

    inner class UsesCompanion {
        fun f() = COMP
    }

    inner class MidUnused {
        inner class DeepUsesOuter {
            fun f() = outerFun()
        }
    }

    inner class MidUsesOuter {
        inner class DeepUnusedBefore {
            fun f() = 1
        }
        fun g() = outerProp
        inner class DeepUnusedAfter {
            fun f() = 1
        }
    }

    inner class MidBothUnused {
        inner class DeepUnused {
            fun f() = 1
        }
    }

    inner class UsesOtherInner {
        fun f() = Unnecessary()
    }

    @Suppress("UnnecessaryInnerClass")
    inner class Suppressed {
        fun f() = 1
    }

    companion object {
        const val COMP = 42
    }
}
