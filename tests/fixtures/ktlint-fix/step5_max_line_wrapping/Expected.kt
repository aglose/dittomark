package test.pkg

class VeryLongTypeNameHere

val veryLongPropertyName:
    VeryLongTypeNameHere = VeryLongTypeNameHere()

fun withLongParam(
    veryLongParameterName:
        VeryLongTypeNameHere,
) {
    val sum =
        veryLongParameterName.toString() +
            "extra"
    println(sum)
}

context(VeryLongTypeNameHere)
fun withCtxReceiver() {}

context(ctx: VeryLongTypeNameHere)
fun withCtxParam() {}
