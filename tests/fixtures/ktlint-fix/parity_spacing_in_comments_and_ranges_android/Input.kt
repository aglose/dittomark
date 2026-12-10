package test.pkg

/**
 * Doc with trailing spaces
 *
 * @param  a   the a
 * @return   something
 */
fun f(a: Int): Int {
    val x = 1  // two spaces before
    val y = 2 //no space after
    val z = 3//neither
    //////// banner ////////
    //region foo
    //endregion
    //noinspection Foo
    //
    //language=json
    val r = 1 .. 2
    val s = 1 ..< 2
    val t = 1..
        2
    val v = 1 ..2
    val w = 1.. 2
    val   multi   =   1   +   2
    foo(a,  b,   c)
    /* block  with  spaces */
    /* trailing in block
       second line
     */
    val q = 1
    // trailing line comment
    return x +  y   // c
}

class K   {
    val a = 1

    fun g()   =   1
}
