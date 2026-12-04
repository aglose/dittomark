package fixtures.funkeyword

fun  twoSpaces() = 1

fun	tab() = 1

fun
newline() = 1

fun`backtick`() = 1

fun `backtickOk`() = 1

fun<T> generic(t: T) = t

fun  <T> genericSpaces(t: T) = t

fun /* comment */ commented() = 1

fun  String.extension() = 1

fun interface Ok {
    fun run()
}

fun  interface Spaced {
    fun  run()
}

val anonymous = fun() = 1
val anonymous2 = fun () = 1
val anonymous3 = fun  () = 1

class A {
    fun  member() {}

    private fun   privateMember() {}
}
