package cases.more

class Q1 { override fun equals(other: Any?,): Boolean = true }
class Q2 { override fun hashCode(vararg x: Int): Int = 1 }
class Q3 { @JvmName("x") override fun hashCode(): Int = 1 }
class Q4 { val x = 1; override fun <T> hashCode(): Int = 1 }
class Q5 { inner class I { override fun hashCode(): Int = 1 } }
interface Q6 { class C { override fun hashCode(): Int = 1 } }
object Q7 { object N { override fun hashCode(): Int = 1 } ; override fun equals(other: Any?) = true }
data object Q8 { override fun hashCode(): Int = 1 }
value class Q9(val x: Int) { override fun hashCode(): Int = 1 }
class Q10 { val p: Any get() = object { override fun hashCode() = 1 } }
class Q11 { val l = { object { override fun hashCode() = 1 } } }
class Q12 { /* c */ companion /* d */ object { override fun hashCode() = 1 } }
class Q13 {
    @Suppress("x")
    /** kdoc after annotation */
    companion object { override fun hashCode() = 1 }
}
class Q14 { companion object
   // then
   { override fun hashCode() = 1 } }
class Q15 {
    val a = 1 // trailing comment
    companion object { override fun hashCode() = 1 }
}
class Q16 {
    val a = 1

    // detached comment

    companion object { override fun hashCode() = 1 }
}
class Q17 {
    /* block */ /** doc */ // line
    companion object { override fun hashCode() = 1 }
}
class Q18 { val o = foo(/* c */ object { override fun hashCode() = 1 }) }
class Q19 {
    val o =
        // comment before the literal
        object { override fun hashCode() = 1 }
}
class Q20 {
    val o = listOf(
        /** doc before the literal */
        object { override fun hashCode() = 1 }
    )
}
fun q21() = object { override fun hashCode() = 1 }
val q22 get() = object { override fun hashCode() = 1 }
class Q23 { private data class D(val x: Int) { class N { override fun hashCode() = 1 } } }
enum class Q24 { A; companion object { override fun hashCode() = 1 } }
class Q25 { override fun hashCode() = 1; override fun toString() = "" }
class Q26 { override fun hashCode(): Int = 1; fun equals(other: Q26): Boolean = true }
class Q27 { override fun `equals`(other: Any?) = true }
class Q28 { override fun equals(other: Any?) = true; override fun hashCode() = 1; class N { override fun hashCode() = 2 } }
class Q29 { internal companion object Factory { override fun hashCode() = 1 } }
class Q30 {
    // comment
    object Named { override fun hashCode() = 1 }
}
abstract class Q31 { abstract override fun hashCode(): Int }
