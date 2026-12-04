// Cases from detekt's ClassOrderingSpec.

// --- case 1
class InOrder(private val x: String) {
    val y = x

    init {
        check(x == "yes")
    }

    constructor(z: Int): this(z.toString())

    fun returnX() = x

    companion object {
        const val IMPORTANT_VALUE = 3
    }
}

// --- case 2
class InOrder(private val x: String) {
    init {
        check(x == "yes")
    }

    val y = x

    constructor(z: Int): this(z.toString())

    fun returnX() = x

    companion object {
        const val IMPORTANT_VALUE = 3
    }
}

// --- case 3
class InOrder {

}

// --- case 4
class InOrder

// --- case 5
class InOrder {
    val y1 = 1
    val y2 = 2
    val y3 = 3
}

// --- case 6
class OutOfOrder(private val x: String) {
    val y = x

    constructor(z: Int): this(z.toString())

    init {
        check(x == "yes")
    }

    fun returnX() = x

    companion object {
        const val IMPORTANT_VALUE = 3
    }
}

// --- case 7
class OutOfOrder(private val x: String) {
    constructor(z: Int): this(z.toString())

    val y = x

    init {
        check(x == "yes")
    }

    fun returnX() = x

    companion object {
        const val IMPORTANT_VALUE = 3
    }
}

// --- case 8
class OutOfOrder(private val x: String) {
    fun returnX() = x

    val y = x

    init {
        check(x == "yes")
    }

    constructor(z: Int): this(z.toString())

    companion object {
        const val IMPORTANT_VALUE = 3
    }
}

// --- case 9
class OutOfOrder(private val x: String) {
    val y = x

    init {
        check(x == "yes")
    }

    constructor(z: Int): this(z.toString())

    companion object {
        const val IMPORTANT_VALUE = 3
    }

    fun returnX() = x
}

// --- case 10
class OutOfOrder(private val x: String) {
    val y = x

    init {
        check(x == "yes")
    }

    constructor(z: Int): this(z.toString())

    class Nested {
        fun foo() = 2
    }

    fun returnX() = x
}

// --- case 11
class OutOfOrder(private val x: String) {
    val y = x

    init {
        check(x == "yes")
    }

    constructor(z: Int): this(z.toString())

    object AnonymousObject {
        fun foo() = 2
    }

    fun returnX() = x
}

// --- case 12
class MultipleMisorders(private val x: String) {
    companion object {
        const val IMPORTANT_VALUE = 3
    }

    class Nested { }

    fun returnX() = x

    class Nested2 { }

    constructor(z: Int): this(z.toString())

    class Nested3 { }

    val y = x
}

// --- case 13
class MultipleMisorders(private val x: String) {
    companion object {
        const val IMPORTANT_VALUE = 3
    }

    fun returnX() = x

    constructor(z: Int): this(z.toString())

    val y = x
}

// --- case 14
class SingleMisOrderAtFirst(private val x: String) {
    companion object {
        const val IMPORTANT_VALUE = 3
    }

    val y = x

    init {
        println(y)
    }

    constructor(z: Int): this(z.toString())


    fun returnX() = x
}

// --- case 15
class ExampleClass {

    var var1 = 1

    fun bar() {

    }

    var var2 = 2

    init {
        /* no-op */
    }

    companion object {
        /* no-op */
    }
}

