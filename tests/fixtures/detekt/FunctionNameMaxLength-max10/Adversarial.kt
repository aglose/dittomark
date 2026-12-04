package adversarial

annotation class Ann(val f: () -> Unit = {})
class Foo

fun exactlyTen() {}
fun elevenChars() {}
fun `ten chars!`() {}
fun `eleven char`() {}
fun `😀😀😀😀😀`() {}
fun `😀😀😀😀😀a`() {}
fun `éééééééééé`() {}
fun `ééééééééééé`() {}
fun 字字字字字字字字字字() {}
fun 字字字字字字字字字字字() {}
fun
    onTheNextLine() {}
fun /* c */ afterAComment() {}
fun <T> genericFunction() {}
fun <T> T.genericExtension() {}
fun String.extensionFunction() {}
fun (() -> Unit).functionTypeExt() {}
fun Foo.Companion.companionExt() {}
infix fun Int.infixFunction(o: Int) = 1
operator fun Foo.operatorFunction(i: Int) = 1
override fun overrideFunction() {}
private operator fun Foo.privateOperator() = 1
suspend fun suspendFunction() {}
external fun externalFunction()
expect fun expectFunction()
@Ann fun annotatedFunction() {}
@Suppress("FunctionNameMaxLength") fun suppressedById() {}
@Suppress("FunctionMaxNameLength") fun suppressedByAlias() {}
@Suppress("FunctionMaxLength") fun notSuppressedByOldAlias() {}
val anon = fun() { fun insideAnonymous() {} }
val lambda = { fun insideALambda() {} }
val getter: Int get() { fun insideAGetter() {}; return 1 }
val literal = object { fun literalMember() {}; val x = { fun literalLambda() {} } }
@Ann({ fun propertyAnnotation() {} }) val annotatedProp = 1
@Ann({ fun functionAnnotation() {} }) fun annotated() {}
@Ann({ fun classAnnotation() {} }) class AnnotatedClass
fun outer(p: () -> Unit = { fun insideDefault() {} }) {
    fun localFunction() {}
    val l = { fun localLambdaFun() {} }
    class Local { fun localMemberFun() {} }
}
class Members(val p: () -> Unit = { fun ctorDefaultFun() {} }) {
    fun memberFunction() {}
    override fun overrideMember() {}
    operator fun operatorMember() {}
    companion object { fun companionMember() {} }
    init { fun insideInitBlock() {} }
    constructor() : this({}) { fun insideConstructor() {} }
}
enum class E { A { fun entryFunction() {}; override fun overrideEntry() {} }; open fun overrideEntry() {} }
fun interface Sam { fun samFunctionName() }
