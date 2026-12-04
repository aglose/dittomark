package adv

class Cb {
    companion {
        @JvmStatic fun main() { throw IllegalStateException("cb") }
        override fun toString(): String = throw IllegalStateException("cb")
    }
}
enum class En { A { object O { @JvmStatic fun main() { throw IllegalStateException("en") } } } }
val topLambda = run { object O2 { @JvmStatic fun main() { throw IllegalStateException("tl") } } }
fun withParam(@W(object { @JvmStatic fun main() { throw IllegalStateException("wp") } }.hashCode()) x: Int) {}
@Target(AnnotationTarget.VALUE_PARAMETER, AnnotationTarget.CLASS, AnnotationTarget.FUNCTION) annotation class W(val v: Int)
@W(object { val o = object { @JvmStatic fun main() { throw IllegalStateException("nested") } } }.hashCode())
class Wc
object Ctx {
    context(x: Int) @JvmStatic fun main() { throw IllegalStateException("ctx") }
}
object Ret {
    @JvmStatic fun main(args: Array<String>): Unit = throw IllegalStateException("ret")
}
class Prop {
    val p: Any get() { return object { @JvmStatic fun main() { throw IllegalStateException("pg") } } }
}
