package o4

annotation class Generated
annotation class Other

class Outer {
    @Target(AnnotationTarget.VALUE_PARAMETER)
    annotation class Nested
}

fun ignoredGenerated(@Generated a: Int, @Generated b: Int, c: Int) {}
fun notIgnored(@Other a: Int, @Other b: Int, c: Int) {}
fun deprecated(@Deprecated("x") a: Int, @kotlin.Deprecated("y") b: Int, c: Int) {}
fun nested(@Outer.Nested a: Int, @Outer.Nested b: Int, c: Int) {}
fun qualified(@o4.Generated a: Int, @o4.Generated b: Int, c: Int) {}
fun jvmName(@kotlin.jvm.JvmName("x") a: Int, b: Int, c: Int) {}
fun suppressUse(@Suppress("x") a: Int, @Suppress("y") b: Int, c: Int) {}
fun withArgs(@Deprecated(message = "m", level = DeprecationLevel.HIDDEN) a: Int, b: Int, c: Int) {}
fun several(@Generated @Other a: Int, @Other @Generated b: Int, c: Int) {}
fun unresolved(@Missing a: Int, @Missing b: Int, c: Int) {}
fun unresolvedQualified(@some.pkg.Missing a: Int, b: Int, c: Int) {}
class Ctor(@Generated val a: Int, @Other val b: Int, c: Int)
class CtorIgnored(@Generated val a: Int, @Generated val b: Int, @Generated val c: Int)
