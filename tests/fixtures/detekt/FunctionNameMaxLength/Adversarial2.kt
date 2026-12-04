@file:Suppress("unused")

package adv2

annotation class Ann

class Foo {
    companion {
        fun In_Companion_Block(P_Arg: Int) {}
        class in_companion_block
    }
    fun Direct_Member() {}
}
class Other {
    companion {
        fun Other_Companion_Block() {}
    }
}
enum class Bar { A { fun In_Entry_Of_Bar() {} } }
enum class Baz { Foo { fun In_Entry_Named_Foo() {} } }
class Contracts {
    fun Contracted(x: Any?): Boolean contract [returns(true) implies (x != null)] = x != null
}
fun `😀`() {}
fun `😀😀😀😀😀😀`() {}
fun aé() {}
fun ab() {}
fun `a b`() {}
/** KDoc. */
@Ann
private fun /* inner */ Documented_Long_Function_Name() {}
fun outerFunction() {
    fun Local_In_Fun_Long_Name() {}
}
val prop: Any by lazy { fun Inside_Lazy_Long_Name() {}; object { fun In_Object_Lit_Long() {} } }
class WithInit {
    init { fun In_Init_Long_Name_Here() {} }
    val d by lazy { fun In_Class_Lazy_Long() {} }
    constructor() { fun In_Ctor_Long_Name_X() {} }
}
object Holder {
    @JvmStatic fun Static_Long_Function_Name() {}
}
interface Api { fun Abstract_Long_Name_Here(); val p: Int get() = run { fun In_Getter_Long_Name() {}; 1 } }
fun Expression_Body_Name() = run { fun In_Expr_Body_Long() {}; 1 }
fun `Backticked Long Function Name`() {}
fun <T> Generic_Long_Name(): T = TODO()
fun Ext.Ext_Long_Name_Here() {}
class Ext
