package t20.com.example

import t20.com.example.foo as myFoo // from same package but with alias, check alias usage
import t20.com.example.other.foo as otherFoo // not from package with used alias

fun f(): Boolean {
    return myFoo() == otherFoo()
}
