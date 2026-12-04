// Adversarial cases, second round: companion blocks, anonymous functions, contracts.
package adversarial2

class CompanionBlock {
    fun f() = 1
    companion {
        fun g() = 2
        val x = 1
    }
    val y = 1
}

class Anonymous {
    fun() {}
    val x = 1
}

class AnonymousExtension {
    fun String.() {}
    val x = 1
}

class WithContract {
    fun f(x: Any?) contract [returns() implies (x != null)] {}
    val y = 1
}

class Destructured {
    fun f() = 1
    val (a, b) = 1 to 2
    val c = 1
}
