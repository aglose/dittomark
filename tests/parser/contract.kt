// Issue 18: a function's `contract [...]` clause.
class C {
    fun contracted() contract [returns()] {}
    fun <T> both(x: T) contract [returns() implies (x != null)] where T : Any = x
}
