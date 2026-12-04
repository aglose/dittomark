package cases

class Excluded {
    fun f(PARAM: Int) {}
    fun g() {
        fun local(PARAM_LOCAL: Int) {}
        val o = object { fun inLiteral(PARAM_LITERAL: Int) {} }
        val l = { fun inLambda(PARAM_LAMBDA: Int) {} }
    }
    object Inner {
        fun inObject(PARAM_OBJECT: Int) {}
    }
    companion object {
        fun inCompanion(PARAM_COMPANION: Int) {}
    }
    class NotExcludedNested {
        fun nested(PARAM_NESTED: Int) {}
    }
    val p = fun(PARAM_ANONYMOUS: Int) {}
}

class Excluded2(val PARAM: Int) {}

class NotExcluded {
    fun f(PARAM_NOT: Int) {}
    class Excluded {
        fun f(PARAM_INNER: Int) {}
    }
}

// Quirk: `containingClass()` passes over objects.
object Excluded3 {
    fun f(PARAM_IN_OBJECT: Int) {}
}

class `Excluded`<T> {
    fun f(PARAM_QUOTED: Int) {}
}

class ExcludedNot {
    fun f(PARAM_PREFIX: Int) {}
}

enum class E {
    Excluded { fun f(PARAM_ENTRY: Int) {} },
    Other { fun f(PARAM_OTHER: Int) {} };
    fun f(PARAM_ENUM: Int) {}
}

interface Excluded {
    fun f(PARAM_INTERFACE: Int)
}

fun Excluded.extension(PARAM_EXTENSION: Int) {}

fun top() {
    class Excluded { fun f(PARAM_LOCAL_CLASS: Int) {} }
}
