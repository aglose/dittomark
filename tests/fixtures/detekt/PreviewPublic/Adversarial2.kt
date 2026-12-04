package p

interface I { fun f() }
open class B(x: Any)
class X : I by object : I {
    override fun f() {}
    @Preview @Composable fun InDelegated() {}
} {
    val o = object { @Preview @Composable fun InMemberLiteral() {} }
    val l = { @Preview @Composable fun InLambdaProp() {} }
    val d by lazy { object { @Preview @Composable fun InDelegate() {} } }
    val g: Any get() = object { @Preview @Composable fun InGetterLiteral() {} }
    constructor(x: Int) : this() {
        object { @Preview @Composable fun InCtorBody() {} }
    }
    constructor(x: String) : this(object { @Preview @Composable fun InDelegationArg() {} })
    constructor() 
    fun m(p: Any = object { @Preview @Composable fun InMemberDefault() {} }) {}
}
class Y(val p: Any = object { @Preview @Composable fun InCtorDefault() {} }) : B(object { @Preview @Composable fun InSuperCall() {} })
enum class En(val a: Any) {
    A(object { @Preview @Composable fun InEntryArg() {} }),
}
@Ann(object { @Preview @Composable fun InAnnotationArg() {} })
fun annotated() {}
val top = object { @Preview @Composable fun InTopLiteral() {} }
val top2 = object : B(object { @Preview @Composable fun InLiteralSuperArg() {} }) {}
object O {
    val n = object { val m = object { @Preview @Composable fun Nested2() {} } }
}
typealias T = Int
fun f() = object { @Preview @Composable fun InExprBody() {} }
val c = when { else -> object { @Preview @Composable fun InWhen() {} } }
