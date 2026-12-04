package adv

import java.io.Serializable

// Two companion objects (a compile error, but it parses): `companionObject()` is
// `companionObjects.singleOrNull()`, so detekt sees none.
class TwoCompanions : Serializable {
    companion object {
        private const val serialVersionUID = 1L
    }
    companion object Second {
        private const val serialVersionUID = 1L
    }
}

class TwoCompanionsBad : Serializable {
    companion object {
        val serialVersionUID = 1
    }
    companion object Second
}

class CompanionNotFirst : Serializable {
    val a = 1
    object Plain {
        val serialVersionUID = 1
    }
    companion object {
        private const val serialVersionUID: Long = 1
    }
}

class CompanionWrong : Serializable {
    object Plain
    companion object Named {
        const val serialVersionUID: Long = 1
    }
}

class Backticked : Serializable {
    companion object {
        private const val `serialVersionUID` = 1L
    }
}

class BacktickedBad : Serializable {
    companion object {
        const val `serialVersionUID` = 1L
    }
}

class Signs : Serializable {
    companion object {
        private const val serialVersionUID = +1L
    }
}

class Overflow : Serializable {
    companion object {
        private const val serialVersionUID = 9223372036854775808L
    }
}

class MinValue : Serializable {
    companion object {
        private const val serialVersionUID = -9223372036854775808L
    }
}

class Parenthesized : Serializable {
    companion object {
        private const val serialVersionUID = (1L)
    }
}

class DoubleMinus : Serializable {
    companion object {
        private const val serialVersionUID = -(-1L)
    }
}

class TypedNullable : Serializable {
    companion object {
        private const val serialVersionUID: Long? = 1
    }
}

class Commented : Serializable {
    companion object {
        /** Doc. */
        private const val serialVersionUID /* c */ = /* d */ 1L // e
    }
}

class Getter : Serializable {
    companion object {
        private val serialVersionUID get() = 1L
    }
}

class Delegated : Serializable {
    companion object {
        private val serialVersionUID by lazy { 1L }
    }
}

class Extension : Serializable {
    companion object {
        private val Int.serialVersionUID: Long get() = 1L
    }
}

class Var : Serializable {
    companion object {
        private var serialVersionUID = 1L
    }
}

class PrivateCompanion : Serializable {
    private companion object {
        const val serialVersionUID = 1L
    }
}

class GenericSer<T> : Serializable where T : Any

class SpacedSuper : /* c */ Serializable /* d */, Cloneable

class Multi : Cloneable, Serializable, Comparable<Multi> {
    override fun compareTo(other: Multi) = 0
}

class Constructed : Serializable() 

class Delegate(s: Serializable) : Serializable by s

class AnnotatedSuper : @Suppress("x") Serializable

class Outer {
    inner class Inner : Serializable
    class Nested : Serializable {
        companion object
    }
    companion object : Serializable {
        val x = 1
    }
}

fun local() {
    class Local : Serializable
    object : Serializable {
        private const val serialVersionUID = 1L
    }
    val o = object : Serializable {
        val serialVersionUID = 1L
    }
    val p = object : Serializable, Runnable {
        override fun run() {}
    }
}

enum class En : Serializable {
    A, B;
    companion object {
        private const val serialVersionUID = 1L
    }
}

enum class EnBad : Serializable {
    A {
        override fun f() = 1
    };
    abstract fun f(): Int
}

sealed class Sealed : Serializable {
    data class D(val x: Int) : Sealed()
    data object O : Sealed()
}

data object DataObj : Serializable

object Obj : Serializable {
    private const val serialVersionUID = 1L
    object Inner : Serializable
}

@Suppress("SerialVersionUIDInSerializableClass")
class Suppressed : Serializable

class SuppressedProperty : Serializable {
    companion object {
        @Suppress("SerialVersionUIDInSerializableClass")
        val serialVersionUID = 1
    }
}

abstract class Abstract : Serializable

interface Iface : Serializable

fun interface FunIface : Serializable { fun f() }

class `Back ticked` : Serializable

value class Value(val x: Int) : Serializable
