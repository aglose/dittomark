@file:Suppress("UNUSED")
package Bad.pkg

import kotlin.math.max

/** doc */
val Top_Script = 1
private val _priv = 1
private val __Priv = 2
const val lower_const = 1
val String.Ext_Prop: Int get() = 1
val (A_d, b_d) = 1 to 2
override val Over_Script = 1

class Inner {
    val Member_X = 1
    companion object {
        val _comp = 1
        const val lower_c = 2
    }
}

object Obj {
    val _objProp = 1
    private val __p = 1
}

fun f() {
    val Local_X = 1
    listOf(1).map { Bad_Param -> Bad_Param }
}

listOf(1).forEach { It_X -> val In_Lambda_Stmt = It_X }
val lambda = { (A, b): Pair<Int, Int> -> A }
if (true) { val In_If_Script = 1 }
val withObj = object { val _inLiteral = 1 }
typealias Probe = Int
