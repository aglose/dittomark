package cases

class Excluded(val BAD: Int, private val PRIVATE_BAD: Int) {
    // Quirk: a secondary constructor's parameters have no containing class.
    constructor(BAD_SECONDARY: String) : this(1, 2)
    class Inner(val BAD_INNER: Int)
}

class ExcludedToo<T>(val BAD: T)

class `Excluded`(val BAD: Int)

class NotExcluded(val BAD: Int) {
    constructor(BAD_SECONDARY: String) : this(1)
}

class XExcluded(val BAD: Int)

object Excluded2 {
    class Nested(val BAD_NESTED: Int)
}

enum class ExcludedEnum(val BAD: Int) { A(1) }

class Outer {
    companion object(val BAD_COMPANION: Int)
    companion object Excluded3(val BAD_NAMED_COMPANION: Int)
}

fun local() {
    class Excluded(val BAD_LOCAL: Int)
    companion object(val BAD_LOCAL_COMPANION: Int)
}

object ExcludedObject(val BAD_OBJECT: Int)
