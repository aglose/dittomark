//ok at file start
// fine
//

package a //x

import kotlin.math.abs//y

/* block */ //c
/** doc */// d

fun f(a: Int) { //x
    val b = 1// y
    val c = 2 //  two spaces
    val d = 3 //	tab
    //noinspection Foo
    //noinspectionFoo
    //region R
    //regionX
    //endregion
    //endregionX
    //language=json
    //language
    //!bang
    ///three
    /// three
    //: colon
    foo(a, /* c */// z
        b)
    /* a */// b
    //todo
    // todo
    //// four
    //	tab only
    if (a > 1) {// open
        return
    }//close
}

class C { // ok
    val x = 1 //ok
    val y = 2//no
    fun g() {} //no space after:x
}

val s = "a//b" //ok
val t = """
    //not a comment
"""//after raw string
val u = 1 /* a */ //b
val v = 1 /* a *///b
