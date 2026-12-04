package app.pkg

// STOPSHIP: line comment
/* STOPSHIP in a block */
/** KDoc STOPSHIP */
class Comments {
    // STOPSHIPSTOPSHIP twice
    // a\STOPSHIP escaped S
    // \\STOPSHIP double backslash
    // \x\STOPSHIP
    // \xSTOPSHIP skipped S
    // \xySTOPSHIP
    // stopship lower case is fine
    // STOPSHI
    //STOPSHIP
    /*STOPSHIP*/
    // ends STOPSHIP
    // STOP SHIP
    /* hidden \u002a\u002f code */
    // \U002A\U002F
    // é STOPSHIP after a non-ASCII letter
    // \é\STOPSHIP
    /* outer /* nested STOPSHIP */ STOPSHIP */
    fun f(): Int {
        val s = "STOPSHIP in a string // STOPSHIP"
        TODO()
    }

    fun g(): Int = TODO("later")

    fun h(): Int = kotlin.TODO("qualified")

    fun i() {
        val x = TODO() // STOPSHIP trailing
        val y = listOf(1).map { TODO() }
        val z = ::TODO
    }

    @Suppress("StopShip")
    fun suppressed() {
        // STOPSHIP suppressed
        TODO()
    }
}

fun top() {
    /** KDoc STOPSHIP inside a function */
    val a = 1
    /** STOPSHIP free KDoc */
    /**/ // STOPSHIP after an empty block comment
}

/** STOPSHIP before a top-level function */
fun top2() = Unit

val p: Int get() = TODO()

// STOPSHIP above the annotation
@Suppress("StopShip")
/* STOPSHIP between the annotation and fun */
fun suppressedTop() {
    // STOPSHIP in body
}

// STOPSHIP above a class
@Suppress("StopShip")
class SuppressedClass // STOPSHIP after the name

fun params(
    // STOPSHIP in a parameter list
    @Suppress("StopShip") a: Int, // STOPSHIP after a parameter
) = a
