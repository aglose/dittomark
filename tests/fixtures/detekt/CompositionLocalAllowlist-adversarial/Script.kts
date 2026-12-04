val LocalScript = compositionLocalOf { 1 }
val LocalPotato = compositionLocalOf { 1 }

fun g() {
    val LocalInScriptFun = staticCompositionLocalOf { 1 }
}
