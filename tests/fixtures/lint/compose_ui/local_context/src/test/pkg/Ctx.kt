package test.pkg

import android.content.Context
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalContext

@Composable
fun Direct() {
    val a = LocalContext.current.resources.configuration
    val b = LocalContext.current.resources
    val c = LocalContext.current.getResources()
    val d = LocalContext.current.resources.getString(1)
    val e = LocalContext.current.getString(1)
    val g = LocalContext.current.getDrawable(1)
    val h = LocalContext.current.getColor(1)
    val i = LocalContext.current.getText(1)
    val j = LocalContext.current.getColorStateList(1)
    val k = LocalContext.current.getSystemService("x")
    val l = androidx.compose.ui.platform.LocalContext.current.resources
    val m = androidx.compose.ui.platform.LocalContext.current.resources.configuration
    val n = (LocalContext.current).resources
    val o = LocalContext.current?.resources
    val p = LocalContext.current.resources?.configuration
    val q = LocalContext.current.getResources().getConfiguration()
    val r = LocalContext.current.resources.getConfiguration()
    val s = (LocalContext.current.resources).configuration
    val t = LocalContext.current.resources.displayMetrics
    val u = LocalContext.current.applicationContext.resources
    val v = LocalContext.current.getString(1, "x")
    val w = LocalContext.current.getString(
        1
    )
    LocalContext.current.resources.configuration.locales
}

@Composable
fun ViaVariables() {
    val context = LocalContext.current
    val r1 = context.resources
    val cfg = context.resources.configuration
    val res = context.resources
    val cfg2 = res.configuration
    val s = context.getString(1)
    val ctx2: Context = LocalContext.current
    ctx2.resources
    val ctx3 = (LocalContext.current)
    ctx3.resources
    var ctx4 = LocalContext.current
    ctx4.getText(2)
    val res2 = LocalContext.current.resources
    res2.configuration
    (context).resources
    context.applicationContext.resources
}

@Composable
fun Lambdas() {
    LocalContext.current.let { it.resources }
    val context = LocalContext.current
    listOf(1).forEach { context.resources }
    run {
        val context = Any()
        context.toString()
    }
    with(context) { resources }
}

fun notComposable(context: Context) {
    context.resources
    context.getString(1)
}

@Composable
fun Param(context: Context = LocalContext.current) {
    context.resources
}

class Holder(val context: Context) {
    @Composable
    fun Member() {
        context.resources
    }
}
