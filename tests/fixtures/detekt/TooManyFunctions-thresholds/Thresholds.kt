package fixtures.toomanyfunctions

class C2 {
    fun f0() = Unit
    fun f1() = Unit
}

class C3 {
    fun f0() = Unit
    fun f1() = Unit
    fun f2() = Unit
}

interface I3 {
    fun f0() = Unit
    fun f1() = Unit
    fun f2() = Unit
}

interface I4 {
    fun f0() = Unit
    fun f1() = Unit
    fun f2() = Unit
    fun f3() = Unit
}

object O4 {
    fun f0() = Unit
    fun f1() = Unit
    fun f2() = Unit
    fun f3() = Unit
}

object O5 {
    fun f0() = Unit
    fun f1() = Unit
    fun f2() = Unit
    fun f3() = Unit
    fun f4() = Unit
}

enum class E5 {
    X;
    fun f0() = Unit
    fun f1() = Unit
    fun f2() = Unit
    fun f3() = Unit
    fun f4() = Unit
}

enum class E6 {
    X;
    fun f0() = Unit
    fun f1() = Unit
    fun f2() = Unit
    fun f3() = Unit
    fun f4() = Unit
    fun f5() = Unit
}

enum class Entry {
    A {
        fun f0() = Unit
        fun f1() = Unit
        fun f2() = Unit
    },
    B {
        fun f0() = Unit
        fun f1() = Unit
    }
}

class WithCompanion {
    companion object {
        fun f0() = Unit
        fun f1() = Unit
        fun f2() = Unit
        fun f3() = Unit
        fun f4() = Unit
    }
}

fun top0() = Unit
fun top1() = Unit
