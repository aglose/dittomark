package test.pkg.a

import androidx.annotation.RestrictTo

open class RestrictedHost {
    @RestrictTo(RestrictTo.Scope.TESTS)
    fun testsOnly() {}

    @RestrictTo(RestrictTo.Scope.SUBCLASSES)
    fun subclassesOnly() {}

    fun selfCall() {
        testsOnly()
        subclassesOnly()
    }
}

@RestrictTo(RestrictTo.Scope.TESTS)
class RestrictedClass {
    fun foo() {}
}
