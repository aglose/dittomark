class A {}
class B {

}
class C { /* comment */ }
class D {
    // comment
}
interface I {}
object O {}
enum class E {
    X {},
    Y,
}
enum class F {}
class G {
    companion object {}
    /** doc */
    companion object Named {}
}
class H {
    /* c */ companion object {}
}
class J {
    private companion object {}
}
class K {
    @Suppress("x") companion object {}
}
val o = object : Runnable {
    override fun run() {}
    inner class Inner {}
}
val p = object {}
fun f() {
    class Local {}
    val q = object { fun g() { class Deep {} } }
}
class L() {}
data class M(val x: Int) {}
annotation class N {}
