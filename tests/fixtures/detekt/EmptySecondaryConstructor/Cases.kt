package cases

class A { constructor() {} }

class B(x: Int) {
    constructor() : this(1) {}
    constructor(a: String) : this(2)
    constructor(a: Long) : this(3) { // c
    }
    constructor(a: Double) : this(4) { println() }
    constructor(a: Float) : this(5) { ; }
    constructor(a: Char) : this(6) { /* c */ }
    private constructor(a: Byte) : this(7) { }
    @Suppress("x") constructor(a: Short) : this(8) {}
    constructor(a: Boolean) : this(9)
    {
    }
}

open class Base(x: Int = 0)

class Sup : Base {
    constructor() : super() {}
    constructor(x: Int) : super(x) { }
}

class Nested {
    constructor() {
        class L { constructor() {} }
    }

    constructor(x: Int) {
        val o = object { inner class Q { constructor() {} } }
    }

    constructor(x: Long) : this(run { class L2 { constructor() {} }; 1 }) { }

    fun f() {
        class L3 { constructor() {} }
    }

    init {
        class L4 { constructor() {} }
    }
}

enum class E {
    X;

    constructor() {}
}
