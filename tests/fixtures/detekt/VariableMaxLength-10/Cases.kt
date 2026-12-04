package cases

class C : I {
    override val tooLongButShouldNotBeReported = "banana"
}

interface I : I2 {
    override val tooLongButShouldNotBeReported: String
}

interface I2 {
    @Suppress("VariableMaxLength") val tooLongButShouldNotBeReported: String
}

interface I3 {
    val tooLongAndReported: String
}

val exactlyTen = 1
val exactlyTen1 = 1
val `exactlyTen` = 1
val `exactly Ten` = 1
val éééééééééé = 1
val ééééééééééé = 1
val `😀😀😀😀😀` = 1
val `😀😀😀😀😀a` = 1
val short = 1
val _ = 1

fun function() {
    val localIsTooLong = 1
    val local = 1
    val (destructuredIsNotAProperty, b) = 1 to 2
}
