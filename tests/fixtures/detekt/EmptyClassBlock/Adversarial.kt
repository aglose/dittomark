package cases

// Attack on the port: odd bodies, names and owners.

class ModifierOnly {
    private
}

class AnnotationOnly {
    @Deprecated("x")
}

class StraySemis { ;; }

class StrayComment { ;; /* c */ }

class ErrorToken { ) }

class ErrorWithComment { ) /* c */ }

enum class EnumOnlyComma { , }

enum class EnumSemiComment { ; // c
}

enum class EnumEntryComment {
    A { /* c */ },
    B {
    },
    `C D` {},
}

interface WithCompanion {
    companion object {}
}

class `named with space` {}

class Outer2 {
    companion object `Back`{}
    private companion object {}
}

fun local() {
    val x = object : Runnable { override fun run() {} }
    class L {}
    object Named {}
    data class D(val a: Int) {}
    fun interface F {}
}

class Gen<T> {}
class WithWhere<T> where T : Any {}
annotation class Ann2 {}
value class V(val x: Int) {}


class {}
object {}
companion object {}
interface {}
fun f() {
    companion object {}
    val o = object { companion object {} }
    enum class E { A { companion object {} } }
}
interface I { companion object {} }
class K {
    companion object
    {
    }
    object
    {}
}
class Gt
{}
class Ws {

}
class Sem { ; }
class Kd {
    /**
     * doc
     */
}
class AfterComment { /* a */ ; }
class Anno { @Suppress("EmptyClassBlock") object Inner {} }
@Suppress("EmptyClassBlock") class Suppressed {}
class Ctx {
    context(a: Int) fun f() {}
}
enum class En { A, ; }
enum class En2 { A; }
enum class En3 { ; companion object {} }
data object DO {}
sealed interface SI {}
expect class Ex {}
