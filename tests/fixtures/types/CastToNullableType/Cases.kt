package castnull

typealias NStr = String?
typealias NNStr = String

open class Base
class Sub : Base()

fun cases(a1: Any, a2: Any, a3: Any, s: String, ns: String?, b1: Base, b2: Base, b3: Base, sub: Sub, cb: CrossBase, cs: CrossSub) {
    val r1 = a1 as String?
    val r2 = a2 as (String)?
    val r3 = a3 as ((Int) -> Unit)?
    val r4 = s as String?
    val r5 = s as CharSequence?
    val r6 = ns as CharSequence?
    val r7 = ns as String?
    val r8 = null as String?
    val r9 = a1 as? String?
    val r10 = a1 as String
    val r11 = b1 as NStr
    val r12 = b2 as NNStr?
    val r13 = b3 as Sub?
    val r14 = sub as Base?
    val r15 = cb as CrossSub?
    val r16 = cs as CrossBase?
    val r17 = b1 as CrossStr?
}

fun smart(a: Any) {
    if (a is String) {
        val x = a as CharSequence?
    }
}

fun <T> genericUnbounded(x: Any) = x as T?
fun <T> genericUnboundedToStr(x: T) = x as String?
fun <T : Number> genericBounded(x: T) = x as Int?
fun <T : Number> genericBoundedSame(x: T) = x as Number?
