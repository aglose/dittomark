package app.pkg

import android.annotation.SuppressLint

class C(@SuppressLint("NewApi") a: Int, @SuppressLint("NewApi") val b: Int) {
    @SuppressLint("NewApi") val member = 1
    @SuppressLint("NewApi") fun member() {}
    fun f(@SuppressLint("NewApi") p: Int, @SuppressLint("SetTextI18n") q: Int, @SuppressLint("HardcodedText") r: Int) {
        @SuppressLint("NewApi") val l1 = 1
        @SuppressLint("UnusedResources") val l2 = 1
        @SuppressLint("SetTextI18n") val l3 = 1
        @SuppressLint("SetTextI18n", "NewApi", "HardcodedText") val l5 = 1
        @SuppressLint(value = ["SetTextI18n", "NewApi"]) val l6 = 1
        @SuppressLint(("NewApi")) val l7 = 1
        @SuppressLint("""NewApi""") val l9 = 1
        @SuppressLint(*arrayOf("NewApi")) val l14 = 1
        @android.annotation.SuppressLint("NewApi") val l16 = 1
        try {} catch (@SuppressLint("NewApi") e: Exception) {}
        when (@SuppressLint("NewApi") val s = 1) { else -> {} }
        val af = fun(@SuppressLint("NewApi") y: Int) = y
    }
    var s: Int = 0
        set(@SuppressLint("NewApi") v) { field = v }
}
fun top(@SuppressLint("NewApi") p: Int) {}
