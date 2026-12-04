package p

class C1 {
    context(x: Int)
    override fun equals(other: Any?): Boolean = true
}

class C2 {
    context(x: Int)
    fun equals(other: Int): Boolean = true
}

class C3 {
    context(x: Int, y: Int)
    override fun hashCode(): Int = 1
}

class C4 {
    context(Int)
    override fun equals(other: Any?): Boolean = false
}

class C5 {
    override fun equals(other: Any?,): Boolean = false
}

class C6 {
    override fun equals(other: Any/*c*/?): Boolean = false
}

class C7 {
    override fun equals(other: Any? /* c */): Boolean = false
}

class C8 {
    override fun equals(other: Any?
    ): Boolean = false
}

class C9 {
    override fun equals(
        other: Any?, // c
    ): Boolean = false
}

class C10 {
    override fun equals(other: (Any?)): Boolean = false
}

class C11 {
    override fun equals(@A other: Any?): Boolean = false
}

class C12 {
    override fun equals(other: Any?): Boolean
}

class C13 {
    override fun equals(other: Any?): Boolean = TODO()
    override fun hashCode(x: Int) = 1
    override fun Int.hashCode() = 1
    fun hashCode() = 1
}

class C14 {
    final override fun equals(other: Any?) = true
}

class C15 {
    override
    fun equals(other: Any?) = true
}

class C16 {
    @Suppress("EqualsAlwaysReturnsTrueOrFalse")
    override fun equals(other: Any?) = true
}

@Suppress("EqualsWithHashCodeExist")
class C17 {
    override fun equals(other: Any?) = other === this
}

class C18 {
    override fun equals(other: Any?) = @Suppress("x") true
}

class C19 {
    override fun equals(other: Any?): Boolean { @A return true }
}

class C20 {
    override fun equals(other: Any?): Boolean {
        return true
        @A return true
    }
}

class C21 {
    override fun equals(other: Any?): Boolean {
        @A @B return true
        return false
    }
}

class C22 {
    override fun equals(other: Any?): Boolean {
        l@ return true
        return true
    }
}

class C23 {
    override fun equals(other: Any?): Boolean {
        (return true)
    }
}
