package test.pkg

class Comments {
    fun statements() {
        //noinspection SdCardPath
        val a = "/sdcard/a"
        val b = "/sdcard/b" //noinspection SdCardPath
        val c = "/sdcard/c"
        // noinspection SdCardPath

        val d = "/sdcard/d"
        //noinspection SdCardPathX
        val e = "/sdcard/e"
        //noinspection sdcardpath
        val f = "/sdcard/f"
        //noinspection AndroidLintSdCardPath
        val g = "/sdcard/g"
        //noinspection Correctness
        val h = "/sdcard/h"
        //noinspection all
        val i = "/sdcard/i"
        val s = "noinspection SdCardPath"
        val j = "/sdcard/j"
        //noinspection Other,SdCardPath
        val k = "/sdcard/k"
        //noinspection Other
        val l = "/sdcard/l"
        println(
            "x",
            //noinspection SdCardPath
            "/sdcard/m",
        )
        println("/sdcard/n",
            "/sdcard/o")
        listOf(a, b, c, d, e, f, g, h, i, s, j, k, l)
    }

    //noinspection SdCardPath
    fun wholeFunction() {
        val p = "/sdcard/p"
        val q = "/sdcard/q"
    }

    //noinspection SdCardPath
    /** Documented. */
    fun afterKdoc() {
        val r = "/sdcard/r"
    }

    /** @noinspection SdCardPath */
    fun inKdoc() {
        val t = "/sdcard/t"
    }

    /**
     * Documented.
     */
    //noinspection SdCardPath
    fun beforeName() {
        val u = "/sdcard/u"
    }

    @Deprecated("x")
    //noinspection SdCardPath
    fun annotatedFirst() {
        val v = "/sdcard/v"
    }

    fun expressionBody() =
        //noinspection SdCardPath
        "/sdcard/w"

    fun notSuppressed() {
        val x = "/sdcard/x"
    }
}

//noinspection SdCardPath
class WholeClass {
    val y = "/sdcard/y"
}
