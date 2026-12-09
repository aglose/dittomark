package test.pkg

import androidx.compose.runtime.Composable

@Composable
fun InTest(s: S2) {
    s.a
    s.aliasedFun()
    val (x, y) = s.pair
}
