package test.wrapping

interface Alpha

interface Beta

open class Base

class Impl :
    Base(),
    Alpha,
    Beta

fun <
    A,
    B
> typedFn(
    first: Int,
    second: String,
    third: Map<
        String,
        Int
    >,
) {
    val block = { x: Int ->
        x +
            1
    }
    val multiParamCall =
        listOf(
            1,
            2,
            3
        )
    val grouped = (
        1 +
            2
    )
    val raw =
        """
        hello
        """.trimIndent()
    println(block(1) + multiParamCall.size + grouped + raw.length)
}
