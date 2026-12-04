abstract class BaseClass {
    protected abstract fun abstractFunction()
}
class Foo : BaseClass() {
    // should not report protected = private visibility
    protected override fun abstractFunction() {
    }
}
