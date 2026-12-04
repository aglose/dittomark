package wrong.place

import java.io.File

class lower_script_class(val Bad: Int, private val _Priv: Int) {
    constructor(Other: String) : this(1, 2)
    class nested_not_checked
    fun Member_Fun(Param: Int) {}
    companion object {
        fun In_Companion(P: Int) {}
    }
}
object lower_object { fun In_Object(Q: Int) {} }
companion object {
    fun In_Script_Companion(R: Int) {}
}
companion object named_script_companion
enum class Script_Enum { lower, Upper; fun x() {} }
interface iface { fun Ab(Z: Int) }
fun Top_Script_Fun(Arg: Int) {
    class local_in_fun
    fun Local_Fun(L: Int) {}
}
fun f(): Int = 1
fun abcdefghijklmnopqrstuvwxyz0123456789() {}
val anon = fun(Anon: Int) { fun Nested_In_Anon() {} }
val lambda = { class in_lambda(val Lp: Int); fun In_Lambda() {} }
println("statement")
if (true) {
    class in_if_statement
    fun In_If_Fun(I: Int) {}
}
run {
    class in_run(val Rp: Int)
    object in_run_object
}
data class Data_Class(val X: Int)
typealias Alias = File
