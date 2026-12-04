abstract class BaseClass {
    protected abstract val abstractProp : Int
}
class Foo : BaseClass() {
    // should not report protected = private visibility
    protected override val abstractProp = 0
}
