package adversarial

class Excluded(x: () -> Unit = { fun inCtorDefault(PARAM: Int) {} }) {
    constructor(a: Int) : this({ fun inDelegationCall(PARAM: Int) {} }) { fun inCtor(PARAM: Int) {} }
    init { fun inInit(PARAM: Int) {} }
    var p: Int
        get() { fun inGetter(PARAM: Int) {}; return 1 }
        set(v) { fun inSetter(PARAM: Int) {} }
    val q by lazy { fun inDelegate(PARAM: Int) {}; 1 }
    inner class NotExcludedInner { fun f(PARAM_INNER: Int) {} }
    enum class NestedEnum { A { fun f(PARAM_ENTRY: Int) {} }; fun g(PARAM_ENUM: Int) {} }
    interface NestedInterface { fun f(PARAM_IFACE: Int) }
    object Obj { object Deeper { fun f(PARAM_DEEP_OBJECT: Int) {} } }
    fun String.ext(PARAM_EXT: Int) {}
    fun g(a: Int = run { fun inDefault(PARAM_DEFAULT: Int) {}; 1 }) {}
}
class Outer {
    object Excluded { fun f(PARAM_OBJECT_NAMED: Int) {} }
    companion object Excluded2 { fun f(PARAM_COMPANION: Int) {} }
}
object Top { class Excluded { fun f(PARAM: Int) {} } }
enum class Excluded { A { fun f(PARAM_IN_ENTRY: Int) {} }; fun g(PARAM: Int) {} }
enum class Other { Excluded { fun f(PARAM: Int) {}; val o = object { fun g(PARAM: Int) {} } } }
val literal = object { fun f(PARAM_LITERAL: Int) {} }
annotation class Excluded
fun interface Excluded { fun f(PARAM: Int) }
data class Excluded(val x: Int) { fun f(PARAM: Int) {} }
class Generic<Excluded> { fun f(PARAM_TYPE_PARAM: Excluded) {} }
fun Excluded(PARAM_FUN_NAMED: Int) {}
