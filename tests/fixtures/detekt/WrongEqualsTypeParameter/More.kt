package cases.more

class W1 { fun equals(other: Any?,): Boolean = true }
class W2 { fun equals(other: Any?) }
class W3 { fun equals(noinline other: String) = true ; fun equals(crossinline other: Any?) = true }
class W4 { fun equals(other: dynamic) = true }
class W5 { fun equals(other: (Any?) -> Unit) = true }
class W6 { fun equals(other: Any?.() -> Unit) = true }
class W7 { operator fun equals(other: W7?): Boolean = true }
class W8 { val x = object : I { fun equals(o: Int) = true } }
interface W9 { companion object { fun equals(o: Int) = true } ; val p get() = object { fun equals(o: Int) = true } }
class W10 { fun equals(other: suspend () -> Unit) = true }
class W11 { fun equals(other: Any? /* c */ = null) = true }
class W12 { fun equals(other : Any?) = true }
class W13 { fun equals(other:Any?) = true }
class W14 { fun equals(other:
     Any?) = true }
class W15 { fun equals(other: kotlin.Any?) = true; fun equals(other: `Any`?) = true }
class W16 { fun equals(other: Any?, ) = true; fun equals(other: Int, ) = true }
class W17 { fun equals(other: Any & Any) = true }
class W18 { fun equals(vararg other: Int) = true }
class W19 { fun equals(other: Any?
    ) = true }
class W20 { val p: Any get() { fun equals(o: Int) = true; return 1 } }
class W21 { constructor() { fun equals(o: Int) = true } }
class W22 { class N { fun equals(o: Int) = true } ; object O { fun equals(o: Int) = true } }
enum class W23 { A { fun equals(o: Int) = true }; }
class W24 { fun equals(other: Any?): Boolean = true; fun equals(other: W24): Boolean = true }
class W25 {
    /** Doc. */
    @Suppress("x")
    fun equals(other: Int) = true
}
class W26 { val l = listOf(1).map { fun equals(o: Int) = true } }
class W27 { fun interface F { fun equals(o: Int): Boolean }; fun equals(o: Int) = true }
class W28 { context(Foo) fun equals(o: Int) = true }
class W29 { fun equals(other: kotlin.Any ?) = true ; fun equals(other: Any?  ) = true; fun equals(  other: Any?) = true }
