package test.pkg.other

import androidx.compose.runtime.annotation.RememberInComposition

fun FocusRequester(): Int = 1

@RememberInComposition
fun otherMake(): Int = 1

class Made @RememberInComposition constructor()

@RememberInComposition
fun String.otherExt(): Int = 1

interface Source {
    @get:RememberInComposition
    val v: Int
}
