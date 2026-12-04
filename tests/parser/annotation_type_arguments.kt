// Issues 48 and 77: an annotation's type arguments are in its user type.
object O { @Other<JvmStatic> fun main() { } }
@Gen<Int> class A
@a.b.C<D>(1) class B
