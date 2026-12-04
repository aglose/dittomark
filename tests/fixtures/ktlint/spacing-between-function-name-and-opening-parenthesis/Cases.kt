package fixtures.fnparen

fun ok() = 1

fun spaced () = 1

fun twoSpaced  () = 1

fun newline
() = 1

fun commented/* c */() = 1

fun commentedSpaced /* c */ () = 1

fun String.extension () = 1

fun <T> generic (t: T) = t

fun `backtick name` () = 1

class A {
    fun member () {}

    constructor ()

    fun call() {
        ok ()
        val f = fun () = 1
    }
}

interface B {
    fun abstract ()
}
