class UnusedPrivateClassTest {

    private data class SomeClass(val name: String)

    private data class AnotherClass(val id: Long)

    fun `verify class is used`(): Boolean {
        val instance = SomeClass(name = "test")
        return AnotherClass::class.java.simpleName == instance::class.java.simpleName
    }

    fun getSomeObject(): ((String) -> Any) = ::InternalClass
    private class InternalClass(val param: String)
}
