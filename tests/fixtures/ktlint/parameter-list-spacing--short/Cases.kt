package fixtures.paramlist

fun fits(
    a:
        Int,
) = 1

fun justFits(
    parameter1234567:
        Int,
) = 1

fun justOver(
    parameter12345678:
        Int,
) = 1

fun longType(
    a:
        Map<String, List<Int>>,
) = 1

fun eolOnType(
    a:
        Int, // a comment that is long enough
) = 1

fun trailingSpaces(
    a:
        Int,
) = 1

class C {
    fun nested(
        parameter12345:
            Int,
        parameter123456:
            Int,
    ) = 1
}
