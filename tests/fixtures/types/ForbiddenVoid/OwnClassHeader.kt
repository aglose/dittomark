package p.header

open class B<T>(x: Any?)
class C : B<Void>(null) {
    class Void
}
class D(x: Void?) : B<Int>(null as Void?) {
    class Void
}
class E<T : Void> {
    class Void
}
