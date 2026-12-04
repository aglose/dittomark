package s1

annotation class Ann

fun positions(x: Int, list: List<Int>) {
    l@ val Labeled_Val = 1
    if (x > 0) val In_If_No_Braces = 1
    if (x > 0) 1 else val In_Else_No_Braces = 2
    for (i in list) val In_For_No_Braces = i
    while (false) val In_While_No_Braces = 1
    do val In_Do_No_Braces = 1 while (false)
    when (x) {
        1 -> val In_When_No_Braces = 1
        else -> {}
    }
    @Ann val Annotated_Local = 1
    @Ann
    val Annotated_Next_Line = 1
    val (A_d, b_d) = run { val In_Destructuring_Init = 1; 1 to 2 }
    val f = { val In_Lambda_In_Property = 1 }
    run { val In_Run = 1 }
    x.let { It_Param -> val In_Let = It_Param }
    val y = x + run { val In_Binary = 1; In_Binary }
    try { val In_Try = 1 } finally { val In_Finally = 1 }
    (run { val In_Parens = 1 })
    list.forEach label@{ val In_Labeled_Lambda_Arg = it }
    val z: Int
    z = run { val In_Assignment = 1; In_Assignment }
    return run { val In_Return = 1 }
}

context(s: String)
val Context_Top: Int get() = 1

class Holder {
    context(s: String)
    val Context_Member: Int get() = 1
    expect val Expect_Member: Int
    val x by lazy { val In_Member_Delegate = 1 }
    val (Bad_Destructuring_Member, b) = 1 to 2
}

expect val Expect_Top: Int
external val External_Top: Int
actual val Actual_Top: Int = 1
const val const_lower = 1
private const val private_const_lower = 1
val (Top_Destructuring, top_b) = 1 to 2
val String.Top_Ext: Int get() = 1
val <T> T.Top_Generic_Ext: Int get() = 1
