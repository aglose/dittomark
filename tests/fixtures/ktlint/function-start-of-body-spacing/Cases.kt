package fixtures.startofbody

fun ok() = 1

fun noSpaceBefore()= 1

fun twoSpacesBefore()  = 1

fun noSpaceAfter() =1

fun twoSpacesAfter() =  1

fun noSpaces()=1

fun newlineAfter() =
    1

fun newlineBefore()
    = 1

fun commentBefore() /* c */= 1

fun commentAfter() =/* c */ 1

fun commentAfterSpaced() = /* c */ 1

fun eolCommentAfter() = // c
    1

fun typed(): Int= 1

fun blockOk() {
}

fun blockNoSpace(){
}

fun blockTwoSpaces()  {
}

fun blockNewline()
{
}

fun blockComment() /* c */ {
}

fun blockCommentTight() /* c */{
}

fun typedBlock(): Int{
    return 1
}

fun withDefault(a: Int=1, b: Int =  2) = a + b

class A {
    fun member(){}

    fun member2()=1

    val p: Int get()= 1

    fun local() {
        fun inner(){}
        val anon = fun(){}
        val anon2 = fun()=1
    }
}

fun <T> generic(t: T): T where T : Any{
    return t
}
