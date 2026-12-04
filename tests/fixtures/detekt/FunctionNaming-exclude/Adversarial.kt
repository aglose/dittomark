package adversarial

class Foo {
    fun Member() {}
    fun local() { fun Local() {} }
    val l = { fun InLambda() {} }
    init { fun InInit() {} }
    val p: Int get() { fun InGetter() {}; return 1 }
    constructor() { fun InCtor() {} }
    class Nested { fun NestedMember() {} }
    object Bar { fun InBar() {} }
    object Other { fun InOther() {} }
    companion object { fun InCompanion() {} }
    val o = object { fun InLiteral() {} }
    fun String.Ext() {}
    @Deprecated("x") fun Annotated() {}
    /** doc */
    fun Documented() {}
}
class NotFoo { companion object Named { fun InNamedCompanion() {} }; companion object Bar { fun InBarCompanion() {} } }
object Bar { fun InObject() {}; class Deep { fun InDeep() {} } }
interface Foo { fun IfaceMember(); fun WithBody() {} }
enum class Foo { A { fun InEntry() {} }; fun EnumMember() {} }
enum class Baz { Foo { fun InFooEntry() {} }, Qux { fun InQuxEntry() {} }; fun BazMember() {} }
class `Foo` { fun QuotedMember() {} }
class MyTest { fun TestMember() {} }
class MyTests { fun TestsMember() {} }
class Companion { fun InClassNamedCompanion() {} }
fun Foo.TopExt() {}
fun Top() {}
val top = object { fun TopLiteral() {} }
fun outer() { class Foo { fun LocalClassMember() {} } }
