package com.example.probe

import kotlin.collections.List

/**
 * KDoc on Outer with link [helperCall].
 */
class Outer(val ctorProp: Int = 1) {
    // Leading line comment on prop
    val prop: String = "hello"

    /**
     * KDoc on method.
     */
    fun method(x: Int): Int {
        helperCall(x) { it + 1 }
        return x
    }

    /** KDoc on unnamed companion. */
    companion object {
        const val CONST = 42
    }
}

class Pruned {
    fun shouldNotVisit(): Int = 1
}

class Kept {
    fun shouldVisit(): Int = 2
}

object NamedObj {
    fun insideObj() {}
}

class WithNamedCompanion {
    companion object NamedComp {
        fun compFun() {}
    }
}

private fun helperCall(a: Int, block: (Int) -> Int): Int = block(a)
