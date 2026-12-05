package fixtures.returntype

fun short():Int = 1

fun exactlyThirtySix12345678():Int = 1

fun exactlyThirtySeven123456789():Int = 1

fun exactlyThirtyEight123456789():Int = 1

fun exactlyThirtyNine1234567890():Int = 1

fun exactlyForty12345678901234567():Int = 1

fun overForty123456789012345678901():Int = 1

fun wrapped123456789012345678901234567890():
    Int = 1

fun wrappedShort():
    Int = 1

fun wrappedTwo():
    Int = 1 + 2 + 3 + 4 + 5 + 6 + 7 + 8 + 9

class Indented {
    fun indented1234567890123456789():Int = 1

    fun indentedLonger12345678901234567():Int = 1
}

fun twoSpaces123456789012345678901():  Int = 1
