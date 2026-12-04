package c35

@Suppress("UnusedPrivateProperty")
class Test {
    private val foo: String = "foo"
    private val bar: String = "bar"
    
    @Suppress("UnusedPrivateProperty")
    class InnerTest {
        private val baz: String = "baz"
    }
}
