package c12

import kotlinx.coroutines.delay
suspend fun foo() { delay(1000) }
suspend fun String.bar() {
    foo()
}
suspend fun  String.baz() = foo()
