package p

class A1 {
    override fun `equals`(other: Any?): Boolean = true
}

class A2 {
    fun `equals`(other: Int): Boolean = true
}

class A3 {
    fun equals(other: @Suppress("x") Any?): Boolean = true
    override fun hashCode() = 1
}

class A3b {
    override fun equals(other: @Suppress("x") Any?): Boolean = true
    override fun hashCode() = 1
}

class A4 {
    val f = fun() {
        class B {
            override fun equals(other: Any?) = true
            fun equals(x: Int) = true
        }
    }
}

class A5 {
    constructor(x: Int) {
        class B {
            override fun equals(other: Any?): Boolean = false
            fun equals(x: Long) = true
        }
        val o = object {
            override fun hashCode() = 1
        }
    }
}

class A6 {
    val p: Int
        get() {
            class B {
                override fun equals(other: Any?): Boolean {
                    return true
                }
                fun equals(x: Short) = true
            }
            return 1
        }
}

class A7 {
    init {
        class B {
            override fun equals(other: Any?): Boolean {
                return true
            }
        }
    }
}

fun interface I1 {
    fun run()
    class N {
        fun equals(x: Int) = true
    }
}

enum class E {
    X {
        override fun toString() = "x"
        fun equals(x: Int) = true
    },
    Y;

    fun equals(x: String) = false
}

class A8 {
    companion object {
        fun equals(x: String) = false
        override fun hashCode() = 1
    }
}

data class D(val x: Int) {
    class Inner {
        override fun hashCode() = 1
    }
}

class A9 {
    fun g(x: Any = object {
        override fun equals(other: Any?) = true
    }) {}
}

class A10 {
    override fun equals(other: Any?) = when {
        else -> true
    }
    override fun hashCode() = 1
}

class A11 {
    override fun equals(other: Any?): Boolean {
        try {
            return true
        } finally {
        }
    }
    override fun hashCode() = 1
}

class A12 {
    override fun equals(other: Any?): Boolean {
        run { return true }
        return true
    }
    override fun hashCode() = 1
}

class A13 {
    override fun equals(other: Any?): Boolean {
        return@equals false
    }
}

class A14 {
    override fun Int.equals(other: Any?): Boolean = true
}

class A15 {
    override fun <T> equals(other: Any?): Boolean = true
}

object O1 {
    override fun equals(other: Any?) = false
}

class A16 {
    val x = {
        fun equals(x: Int) = true
        override fun hashCode() = 1
    }
}

class A17 {
    override fun equals(other: kotlin.Any?) = true
    override fun hashCode() = 0
}

class A18 {
    override fun equals(other: Any ?) = true
}

class A19 {
    override fun equals(vararg other: Any?) = true
}

class A20 {
    override fun equals(other: Any? = null) = true
}

class A21 {
    override fun equals(other: /* c */ Any?) = true
}

class A22 {
    override fun equals(other: Any?): Boolean = /* c */ true
}

class A23 {
    override fun equals(other: Any?): Boolean {
        // c
        return /* c */ false
    }
    override fun hashCode() = 1
}

class A24 {
    override fun equals(other: Any?): Boolean {
        @Suppress("x")
        return false
    }
}

class A25 {
    override fun equals(other: Any?): Boolean {
        if (other == null) return false
        return false
    }
}

class A26 {
    override fun equals(other: Any?): Boolean {
        l@ return false
    }
}

class A27 {
    override fun equals(other: Any?): Boolean = (true)
}

class A28 {
    override fun equals(other: Any?): Boolean = 1
    override fun equals(other: Any?): Boolean = "true"
}

interface I2 {
    override fun equals(other: Any?): Boolean
    fun equals(x: Int): Boolean
}

class A29 {
    inner class Inner {
        fun equals(a: Any?, b: Any?) = true
        fun equals() = true
        fun equals(a: Any) = true
    }
}

class A30 {
    fun foo() {
        val o = object {
            fun equals(x: Int) = true
        }
    }
}

val top = object {
    fun equals(x: Int) = true
    override fun equals(other: Any?) = false
}

class A31 {
    override fun equals(other: Any?): Boolean {
        fun g(): Boolean {
            return true
        }
        return true
    }
}

class A32 {
    override fun equals(other: Any?): Boolean {
        val f = fun(): Boolean { return false }
        return true
    }
}

class A33 {
    override fun equals(other: Any?): Boolean {
        return
    }
}

class A34 {
    override fun equals(other: Any?) = if (true) true else false
}

class A35 {
    override fun equals(other: Any?) = return true
}

class `A 36` {
    override fun equals(other: Any?) = true
}

class A37 {
    override fun equals(other: Any?): Boolean { return true; return false }
}
