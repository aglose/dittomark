package com.example

import java.time.format.DateTimeFormatter.ofPattern

class Dates {
    fun f(p: String, q: Int = 1) {
        ofPattern("Y\tYYYY-MM")
        ofPattern("YYYY-MM ")
        ofPattern("ABYYYY-MM")
        ofPattern("""YYYY-MM
""")
        ofPattern("""
YYYY-MM""")
        ofPattern("YY" + p + "YY-MM")
        ofPattern("YYYY-MM" + 1)
        listOf("").forEach { ofPattern("YYYY-$it-MM") }
        ofPattern("YYYY-MM" + ("dd"))
        ofPattern("YYYY-MM" + p + "x")
    }
}
