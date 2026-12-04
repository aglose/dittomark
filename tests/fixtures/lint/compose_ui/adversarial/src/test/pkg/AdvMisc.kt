package test.pkg

import android.content.Context
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.intl.Locale
import androidx.compose.ui.text.intl.LocaleList

const val TAG = "en_US"
val NON_CONST = "en_US"

object Tags {
    const val IN_OBJECT = "en_US"
}

class Shadowing {
    val TAG = "en-US"
    fun f() = Locale(TAG)
}

fun locales(p: String = "en_US") {
    Locale(TAG)
    Locale(p)
    Locale("en" + "_" + "US")
    Locale("${"en"}_US")
    Locale("en\u005FUS")
    Locale("""en_US""")
    Locale(languageTag = "en_US")
    LocaleList("en_US,fr-FR")
    LocaleList(languageTags = "en_US")
    LocaleList(Locale("en_US"))
    Locale("en_US".lowercase())
    Locale(if (p.isEmpty()) "en_US" else "fr_FR")
    Locale(("en_US"))
    Locale(when { else -> "en_US" })
    Locale("""
        en_US
    """.trimIndent())
    java.util.Locale("en_US")
    androidx.compose.ui.text.intl.Locale("en_US")
}

fun colors() {
    Color(0xFF0000)
    Color(0xff0000L)
    Color(color = 0xFF0000)
    Color(0x0)
    Color(0XFF0000)
    Color(0xFF_00_00)
    Color(0xFFFF0000)
    Color((0xFF0000))
    Color(-0xFF0000)
    Color(0xFF0000.toInt())
    Color(0xFF0000, 1)
    Color(0b1010)
    Color(16711680)
    Color(0x00FF0000L)
    Color(0xFF0000l)
    androidx.compose.ui.graphics.Color(0x123)
    val c = Color(0xFFFFFFFFF)
}

class ColorShadow {
    fun Color(x: Int) = x
    fun use() = Color(0xFF0000)
}

@Composable
fun ShadowedLocalContext() {
    val context = LocalContext.current
    run {
        val context = Any() as Context
        context.resources
    }
    when (val context = Any() as Context) {
        else -> context.resources
    }
    listOf(1).forEach { context -> context.toString() }
    for (context in listOf(Any() as Context)) {
        context.resources
    }
    try {
    } catch (context: Exception) {
        context.toString()
    }
    val (a, b) = Pair(context.resources, context.getString(1))
}

@Composable
fun ShadowedByLambdaParam(contexts: List<Context>) {
    val context = LocalContext.current
    contexts.forEach { context -> context.resources }
    contexts.forEach { context.resources }
    contexts.forEachIndexed { _, context -> context.resources }
}

@Composable
fun locale() {
    java.util.Locale.getDefault()
    val l = java.util.Locale.getDefault()
    if (true) java.util.Locale.getDefault()
    val o = object { val x = java.util.Locale.getDefault() }
}

@Composable
fun Context.Receivers() {
    resources.configuration
    this.resources
    getString(1)
}
