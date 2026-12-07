package app

import android.annotation.SuppressLint
import android.content.Context
import android.content.res.AssetManager

class Other {
    fun getLocales(): Array<String> = emptyArray()
}

fun check(ctx: Context, am: AssetManager, nullableAm: AssetManager?, other: Other) {
    val a = am.getLocales()
    val b = am.locales
    val c = ctx.assets.getLocales()
    val d = ctx.assets.locales
    val e = nullableAm?.getLocales()
    val ok = other.getLocales()
    println("$a $b $c $d $e $ok")
}

@Suppress("GetLocales")
fun suppressed1(am: AssetManager) {
    am.getLocales()
}

@SuppressLint("GetLocales")
fun suppressed2(am: AssetManager) {
    am.locales
}
