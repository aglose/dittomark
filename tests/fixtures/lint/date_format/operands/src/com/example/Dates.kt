package com.example

import java.time.format.DateTimeFormatter.ofPattern

class Dates {
    fun f(p: String) {
        ofPattern("YYYY-MM$")
        ofPattern("""YYYY-MM$""")
        ofPattern("YYYY-MM$")
        ofPattern("""aYYYY-MM""")
        ofPattern("""YYYY-MM""" + "x")
        ofPattern("a'YYYY-MM")
        ofPattern("'YYYY-MM")
        ofPattern("YYYY-MM$p")
        ofPattern("YYYY-MM${p}")
        ofPattern("""YYYY-MM"x""")
        ofPattern("""YYYY-MM${"$"}""")
        ofPattern("""YYYY-MM${'$'}x""")
        ofPattern("YYYY-MM  ")
    }
}
