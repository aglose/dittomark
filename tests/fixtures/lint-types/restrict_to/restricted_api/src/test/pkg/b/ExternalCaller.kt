package test.pkg.b

import test.pkg.a.RestrictedClass
import test.pkg.a.RestrictedHost

class SubHost : RestrictedHost() {
    fun fromSub() {
        testsOnly()
        subclassesOnly()
    }
}

fun externalCalls(h: RestrictedHost, c: RestrictedClass) {
    h.testsOnly()
    h.subclassesOnly()
    c.foo()
    RestrictedClass()
}
