package com.example

import java.time.format.DateTimeFormatter.ofPattern

const val P1 = "YYYY-MM"
val P2 = "YYYY-MM"

class Dates {
    val p3 = "YYYY-MM"
    fun f(p: String) {
        val p4 = "YYYY-MM"
        var p5 = "YYYY-MM"
        ofPattern("YYYY-MM")
        ofPattern("abYYYY-MM")
        ofPattern("\tYYYY-MM")
        ofPattern("YYYY\t-MM")
        ofPattern("YYYY-MM\t")
        ofPattern("YYYY-MM")
        ofPattern("a\tYYYY-MM")
        ofPattern("YY${p}YY-MM")
        ofPattern("YY${p}-MM")
        ofPattern("$p-MM-YY")
        ofPattern("YYYY-MM" + p)
        ofPattern(p + "YYYY-MM")
        ofPattern("""YYYY-MM""")
        ofPattern("""YYYY-MM${'$'}""")
        ofPattern("YYYY-\$MM")
        ofPattern("\"YYYY-MM")
        ofPattern("YYYY-MM" + "dd" + "x")
    }
}
