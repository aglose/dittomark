package test

interface Alpha
interface Beta
open class OpenOne
open class OpenTwo
class FinalOne : Alpha
class FinalTwo

fun badStringAsInt(s: String) {
    println(s as Int)
}

fun badSafeCast(s: String) {
    println((s as? Int) ?: 0)
}

fun badNullableToNonNull(sn: String?) {
    println(sn as Int)
}

fun badOpenClasses(o: OpenOne) {
    println(o as OpenTwo)
}

fun badFinalToInterface(f: FinalOne) {
    println(f as Beta)
}

fun badFinalToFinal(f: FinalOne) {
    println(f as FinalTwo)
}

fun badNullToNonNull() {
    println(null as Int)
}

fun badAfterSmartCast(a: Any) {
    if (a is String) {
        println(a as Int)
    }
}

fun compliant(a: Any, s: String, sn: String?, o: OpenOne, f: FinalOne, alpha: Alpha, n: Int) {
    println(a as Int)
    println((a as? Int) ?: 0)
    println(s as CharSequence)
    println(sn as Int?)
    println(sn as? Int?)
    println(null as? Int)
    println(o as Beta)
    println(alpha as Beta)
    println(f as Alpha)
    println(n as Long)
    println(s as java.io.Serializable)
    @Suppress("CAST_NEVER_SUCCEEDS")
    println(s as Int)
}
