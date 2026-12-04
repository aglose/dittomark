package fixtures.methodoverloading

fun x() {}
fun x(i: Int) {}
fun x(i: Int, j: Int) {}

// Different receivers: different methods.
fun Boolean.foo() {}
fun Int.foo() {}
fun Long.foo() {}

// The same receiver.
fun Int.bar() {}
fun Int.bar(i: Int) {}
fun Int.bar(i: String) {}

// A nullable receiver is another receiver.
fun String?.baz() {}
fun String?.baz(i: Int) {}
fun String?.baz(i: String) {}
fun String.baz() {}
fun String.baz(i: Int) {}

// The receiver is compared as written.
fun List<Int>.qux() {}
fun List<Int>.qux(i: Int) {}
fun List< Int >.qux(i: String) {}
fun kotlin.collections.List<Int>.qux(i: Long) {}

fun Map<String, Int>.quux() {}
fun Map<String, Int>.quux(i: Int) {}
fun Map<String, Int>.quux(i: String) {}

// Generic, functional and annotated receivers.
fun <T> T.gen() {}
fun <T> T.gen(i: Int) {}
fun <T> T.gen(i: String) {}

fun (() -> Unit).fn() {}
fun (() -> Unit).fn(i: Int) {}
fun (() -> Unit).fn(i: String) {}

fun (Int.(String) -> Unit)?.fn2() {}
fun (Int.(String) -> Unit)?.fn2(i: Int) {}
fun (Int.(String) -> Unit)?.fn2(i: String) {}

annotation class Ann

fun @receiver:Ann String.ann() {}
fun @receiver:Ann String.ann(i: Int) {}
fun @receiver:Ann String.ann(i: String) {}

fun Outer.Inner.nested() {}
fun Outer.Inner.nested(i: Int) {}
fun Outer.Inner.nested(i: String) {}

fun Int . spaced() {}
fun Int /* c */ . spaced(i: Int) {}
fun Int
    .spaced(i: String) {}

class Outer {
    class Inner
}

// Names in backticks.
fun `two words`() {}
fun `two words`(i: Int) {}
fun `two words`(i: String) {}

fun `quoted`() {}
fun quoted(i: Int) {}
fun quoted(i: String) {}

// Other declarations of the same name are not methods.
val x = 1
class x
