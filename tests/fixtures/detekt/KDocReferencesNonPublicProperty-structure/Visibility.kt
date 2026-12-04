package cases

/**
 * [prot], [intern], [priv], [ctorPriv], [ctorPlain], [labelled][Other], [`back tick`], [back tick].
 */
open class Visibility(private val ctorPriv: Int, ctorPlain: Int) {
    protected val prot = 1
    internal val intern = 2
    private val priv = 3
    private val labelled = 4
    private val `back tick` = 5
}

/**
 * An interface: [ip].
 */
interface Iface {
    private val ip: Int get() = 1
}

/**
 * An enum: [ep].
 */
enum class En {
    /**
     * An entry: [ep], [entryOwn].
     */
    A {
        private val entryOwn = 1
    },
    B;

    private val ep = 1
}

fun holder() {
    /**
     * A local class: [lp].
     */
    class Local {
        private val lp = 1
    }
}

object Holder {
    /**
     * A class in an object: [hp].
     */
    class InObject {
        private val hp = 1
    }
}

val holderProperty = object {
    /**
     * A class in an object literal: [op].
     */
    inner class InLiteral {
        private val op = 1
    }
}

/** Without brackets: plain. */
class NoBrackets {
    private val plain = 1
}

/**
 * Twice [twice] and [twice].
 */
class Twice {
    private val twice = 1
    private val twice2 = 1
}

/**
 * [x]
 */
class FunctionType(val f: (x: Int) -> Unit) {
    private val x = 1
}

/**
 * [y]
 */
class DestructuringLocal {
    fun f() {
        val (y, z) = 1 to 2
    }

    private val y = 1
}
