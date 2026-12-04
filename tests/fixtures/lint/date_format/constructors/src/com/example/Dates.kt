package com.example

import android.icu.util.ULocale
import java.text.DateFormatSymbols
import java.text.SimpleDateFormat
import java.time.format.DateTimeFormatter
import java.time.format.DateTimeFormatter.ofPattern
import java.util.Locale

const val PATTERN = "YYYY-MM-dd"

class Dates(val loc: Locale) {
    fun f(sym: DateFormatSymbols, p: String) {
        SimpleDateFormat()
        SimpleDateFormat("YYYY" + "-MM")
        SimpleDateFormat("YYYY-MM-dd", sym)
        SimpleDateFormat("YYYY-MM-dd", DateFormatSymbols.getInstance())
        SimpleDateFormat("YYYY-MM-dd", loc)
        SimpleDateFormat("YYYY-MM-dd", Locale.getDefault())
        android.icu.text.SimpleDateFormat("YYYY-MM-dd", ULocale.US)
        android.icu.text.SimpleDateFormat("YYYY-MM-dd", "x", ULocale.US)
        android.icu.text.SimpleDateFormat("YYYY-MM-dd", Locale.US)
        ofPattern("Y-MM 'Y' YY")
        ofPattern("'Y' MM YYY")
        ofPattern("YYYY ww")
        ofPattern("YYYY MM yy")
        ofPattern("YYYY MM uu")
        DateTimeFormatter.ofPattern("${p}YYYY-MM")
        DateTimeFormatter.ofPattern("YYYY-$p-MM")
        DateTimeFormatter.ofPattern("""
            YYYY-MM""")
        DateTimeFormatter.ofPattern(("YYYY-MM"))
        DateTimeFormatter.ofPattern(p)
        DateTimeFormatter.ofPattern("YYYY-MM")
    }
}
