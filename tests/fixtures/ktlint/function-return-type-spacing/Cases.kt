package fixtures.returntype

fun ok(): Int = 1

fun before() : Int = 1

fun noSpace():Int = 1

fun twoSpaces():  Int = 1

fun both()  :Int = 1

fun newlineAfter():
    Int = 1

fun newlineBefore()
    : Int = 1

fun commentAfter():/* c */Int = 1

fun commentAfterSpaced(): /* c */ Int = 1

fun commentBefore() /* c */: Int = 1

fun String.ext():String = this

fun <T> generic(t: T):T = t

fun noReturnType() {}

class A {
    fun member():Unit {}

    val p: Int get() = 1

    fun local() {
        fun inner():Int = 1
        val anon = fun():Int = 1
        val anon2 = fun() : Int = 1
    }
}

interface B {
    fun abstract():Int
}

fun aVeryLongFunctionNameThatGoesOnAndOn(parameterOne: String, parameterTwo: String, parameterThree: Int):String = parameterOne

fun aVeryLongFunctionNameThatGoesOnAndOnAndOn(parameterOne: String, parameterTwo: String, parameterThree: Int):
    String = parameterOne

fun justUnder(parameterOne: String, parameterTwo: String, parameterThree: Int, parameterFour: Int, p5: Int, p:
    String
) = parameterOne

fun lambdaDefault(block: () -> Unit = {}):Int = 1

fun unicode(s: String = "ééééé"):String = s
