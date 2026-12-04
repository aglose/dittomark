package test.pkg

import android.os.LocaleList
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.core.os.LocaleListCompat
import java.util.Locale

@Composable
fun Direct() {
    val a = Locale.getDefault()
    val b = Locale.getDefault(Locale.Category.FORMAT)
    val c = LocaleList.getAdjustedDefault()
    val d = LocaleListCompat.getAdjustedDefault()
    val e = java.util.Locale.getDefault()
    val f = remember { Locale.getDefault() }
    val g = object {
        val inner = Locale.getDefault()
    }
    val h = Locale.getDefault().language
    if (true) {
        Locale.getDefault()
    }
    val i = LocaleList.getDefault()
}

@Composable
fun WithDefault(locale: Locale = Locale.getDefault()) {}

fun notComposable() {
    Locale.getDefault()
}

@Composable
fun Outer() {
    fun local() = Locale.getDefault()
    val lambda = { Locale.getDefault() }
}

class Holder {
    val prop = Locale.getDefault()

    @Composable
    fun Member(): String = Locale.getDefault().language

    val getter: Locale
        @Composable get() = Locale.getDefault()
}

@androidx.compose.runtime.Composable
fun Qualified() = Locale.getDefault()
