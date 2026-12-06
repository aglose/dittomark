package test.pkg

import android.annotation.SuppressLint

class Outer {
    private val outerVal = 1
    private var outerVar = 2
    private val outerGetterVal: Int
        get() = 3
    private lateinit var outerLateinit: String
    private fun outerFun() {}

    companion object {
        private const val COMP_CONST = "const"
        private val compVal = 10
        private fun compFun() {}

        fun createOuter(): Outer = Outer()
        fun callOuterFun(o: Outer) {
            o.outerFun()
            val x = o.outerVal
        }
    }

    private constructor()
    constructor(x: Int) : this()

    inner class Inner {
        private fun innerFun() {}
        private val innerVal = 4

        fun accessOuter() {
            outerFun()
            val a = outerVal
            val b = outerVar
            outerVar = 5
            val c = outerGetterVal
            val d = outerLateinit
            val e = COMP_CONST
            val f = compVal
            compFun()
        }
    }

    class NestedPrivateCtor private constructor() {
        private fun nestedFun() {}
    }

    private class PrivateNestedClass {
        fun pubFun() {}
    }

    private class PrivateExplicitCtor private constructor()

    fun accessInner(i: Inner, n: NestedPrivateCtor) {
        i.innerFun()
        val x = i.innerVal
        NestedPrivateCtor()
        n.nestedFun()
        val p = PrivateNestedClass()
        p.pubFun()
        val p2 = PrivateExplicitCtor()
    }

    fun anonymousAccess(): Runnable {
        return object : Runnable {
            override fun run() {
                outerFun()
            }
        }
    }

    fun sameClassAccess(other: Outer) {
        outerFun()
        other.outerFun()
        val x = other.outerVal
    }

    @SuppressLint("SyntheticAccessor")
    fun suppressedMethod(i: Inner) {
        i.innerFun()
    }
}

class OuterWithNamedCompanion {
    private constructor()
    private fun privFun() {}

    companion object Named {
        fun make(): OuterWithNamedCompanion = OuterWithNamedCompanion()
        fun call(o: OuterWithNamedCompanion) {
            o.privFun()
        }
    }
}

sealed class SealedOuter {
    class Sub : SealedOuter()
}

private fun topLevelPrivate() {}

class TopLevelAccessor {
    fun callTop() {
        topLevelPrivate()
    }
}
