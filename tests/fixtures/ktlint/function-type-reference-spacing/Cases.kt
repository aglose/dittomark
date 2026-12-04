package fixtures.typereference

fun String.ok() = 1

fun String .spaceBeforeDot() = 1

fun String. spaceAfterDot() = 1

fun String.spaceAfterName () = 1

fun String . allSpaces () = 1

fun String?.nullableOk() = 1

fun String ?.nullableSpace() = 1

fun ( String ) ?.parenNullable() = 1

fun (String?) . parenInner() = 1

fun List<String> .generic() = 1

fun <T> T .typeParam() = 1

fun String/* c */.commented() = 1

fun String /* c */ .commentedSpaced() = 1

fun String
    .newline() = 1

fun (() -> Unit).lambdaOk() = 1

fun (() -> Unit) .lambdaSpace() = 1

fun noReceiver () = 1

class A {
    fun Int .member() = 1

    val Int .prop get() = 1
}

fun outer() {
    val f = fun String .() = 1
}

annotation class Ann

fun @Ann String ? . annotated() = 1
