package case01

interface SameFileIface

class Simple(val x: Int)
class WithVar(var x: Int)
class WithBodyVal(val x: Int) {
    val y: String = "a"
}
class WithBodyVar(val x: Int) {
    var y: Int = 1
}
class NoPrimaryCtor {
    val x: Int = 1
}
class WithDefaults(val x: Int) {
    override fun equals(other: Any?) = true
    override fun hashCode() = 0
    override fun toString() = ""
    fun copy(x: Int) = WithDefaults(x)
}
class BadCopy(val x: Int) {
    fun copy(x: String) = BadCopy(1)
}
class NonPropParam(x: Int, val y: Int)
class WithMethod(val x: Int) {
    fun work() {}
}
class WithDelegate(val x: Int) {
    val y by lazy { 1 }
}
class WithGetter(val x: Int) {
    val y: Int get() = x
}
class WithSetterBody(val x: Int) {
    var y: Int = 1
        set(v) { field = v }
}
class WithEmptySetter(val x: Int) {
    var y: Int = 1
        private set
}
abstract class Abs(val x: Int)
open class Opn(val x: Int)
sealed class Sld(val x: Int)
enum class Enm(val x: Int) { A(1) }
@JvmInline value class ValCls(val x: Int)
class Outer {
    inner class Inn(val x: Int)
}
data class Dat(val x: Int)
class PrivCtor private constructor(val x: Int)
class ImplIface(val x: Int) : SameFileIface
class DelegatedIface(val x: Int, i: SameFileIface) : SameFileIface by i
class ExternalIface(val x: Int) : java.io.Serializable
class WithInit(val x: Int) {
    init { println(x) }
}
class WithCompanion(val x: Int) {
    companion object {}
}
@Suppress("UseDataClass")
class Suppressed(val x: Int)
