// Parameters and declarations in unusual places.
package typedprobe

fun varargs(vararg flags: Boolean, count: Int) {}
fun varargStrings(vararg names: String) {}
fun varargNullable(vararg maybe: Boolean?) {}

val namedFunctionType: (flag: Boolean, count: Int) -> Unit = { _, _ -> }
fun acceptsNamedFunctionType(callback: (enabled: Boolean) -> Unit) {}
val namedReceiverFunctionType: Boolean.(enabled: Boolean) -> Unit = {}

class WithSetter {
    var setterFlag: Boolean = false
        set(value) {
            field = value
        }
    var getterAndSetter: Boolean = true
        get() = field
        set(newValue) {
            field = newValue
        }
}

val anonymousFunction = fun(flag: Boolean): Boolean = flag
val anonymousFunctionUntyped: (Boolean) -> Boolean = fun(flag) = flag

fun Boolean.receiverFun(flag: Boolean) {}

class Secondary(val a: Boolean) {
    constructor(b: Int, c: Boolean) : this(c)
    init {
        val inInit: Boolean = true
    }
}

class PrimaryPlain(a: Boolean, b: Int)
enum class Colors(val isDark: Boolean) { Black(true), White(false) }
data class Data(val isOk: Boolean, val count: Int)
@JvmInline
value class Wrapper(val isWrapped: Boolean)
annotation class Marker(val flag: Boolean = true)
interface Callback {
    fun onChange(enabled: Boolean)
    val callbackFlag: Boolean
}

fun localFunction() {
    fun inner(flag: Boolean) {}
    inner(true)
}

object Obj {
    @JvmField
    val jvmField: Boolean = true
    @JvmStatic
    fun jvmStaticFun(flag: Boolean) {}
}

fun lateinit() {
    class Local(val localCtor: Boolean)
}

class Lateinit {
    lateinit var late: String
    val delegatedFlag: Boolean by lazy { true }
}
