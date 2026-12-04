package cases

// A function's `contract [ … ]` clause (an experimental syntax) before its body.
class C {
    fun contracted() contract [returns()] {}

    fun <T> constrained(x: T) contract [returns() implies (x != null)] where T : Any {
    }

    fun withBody(x: Int?) contract [returns() implies (x != null)] {
        println(x)
    }
}
