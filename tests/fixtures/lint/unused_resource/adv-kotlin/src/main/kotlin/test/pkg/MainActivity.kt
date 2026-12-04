package test.pkg

import android.app.Activity
import android.os.Bundle
import test.pkg.R.string.kt_import_used
import test.pkg.R.string.kt_import_unused
import test.pkg.R.string
import test.pkg.R.string.kt_alias_import as Aliased

enum class E(val id: Int) { A(R.string.kt_in_enum) }

class MainActivity : Activity() {
    companion object { val c = R.string.kt_in_companion }
    init { println(R.string.kt_in_init) }
    val g: Int get() = R.string.kt_in_getter
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val l = { R.string.kt_in_lambda }
        val o = object { val x = R.string.kt_in_object }
        val w = when { true -> R.string.kt_in_when; else -> 0 }
        val raw = """R.string.kt_raw_string"""
        val rawT = """${R.string.kt_raw_template}"""
        val p = (R).string.kt_paren
        val nn = R!!.string.kt_not_null
        val k = R.string::class
        val i = kt_import_used + string.kt_nested + Aliased
        run label@{ return@label R.string.kt_label }
        val get = R.string.kt_reference_get.let { it }
        val a = @Suppress("x") R.string.kt_after_annotation
        println("$l $o $w $raw $rawT $p $nn $k $i $get $a")
    }
}

class Holder {
    val R = Q
    val x = this.R.string.kt_this_r
    fun R() = Q
    val y = R().string.kt_fun_r
}

object Q { object string { const val kt_this_r = 0; const val kt_fun_r = 0 } }
