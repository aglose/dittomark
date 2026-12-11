package adv1

import advshared.LocalShared
import advshared.plainHelper
import advshared.sharedComposableProp
import advshared.sharedReadOnly
import advshared.sharedReadOnlyProp
import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf

val LocalName = compositionLocalOf { "name" }

@Composable
fun CrossFileReadOnly(): Int = sharedReadOnly()

@Composable
fun CrossFileReadOnlyProp(): Int = sharedReadOnlyProp

@Composable
fun CrossFileComposableProp(): Int = sharedComposableProp

@Composable
fun LocalToString(): String = LocalShared.current.toString()

@Composable
fun Template(): String = "${LocalName.current}!"

@Composable
fun Branches(flag: Boolean): String = if (flag) LocalName.current else "none"

@Composable
fun WhenBranches(count: Int): String = when (count) {
    0 -> LocalName.current
    else -> "many"
}

@Composable
fun Arithmetic(): Int = LocalShared.current + 1

@Composable
fun Comparison(): Boolean = LocalShared.current > 1

@Composable
fun WithPlainHelper(): Int = LocalShared.current + plainHelper()

@Composable
fun NotNull(): Int = LocalShared.current!!.inc()

@Composable
fun LocalVal(): String {
    val name = LocalName.current
    return name.uppercase()
}

@Composable
fun Elvis(value: String?): String = value ?: LocalName.current

@Composable
fun InRange(): Boolean = LocalShared.current in 0..10

@Composable
fun ListOf(): List<String> = listOf(LocalName.current)

@Composable
fun LetIt(): String = LocalName.current.let { it }

@Composable
fun Paren(): String = (LocalName.current)

@Composable
fun Cast(): String = (LocalName.current as CharSequence).toString()

@Composable
fun IsCheck(): Boolean = LocalName.current is String

data class Pt(val x: Int)

@Composable
fun DataEquals(p: Pt, q: Pt): Boolean = p == q && LocalShared.current > 0

@Composable
fun Copy(p: Pt): Pt = p.copy(x = LocalShared.current)

@Composable
fun ToPair(): Pair<String, Int> = LocalName.current to 1

@Composable
fun StringBuild(): String = StringBuilder().append(LocalName.current).toString()

/** Documented. */
@Composable
fun Documented(): String = LocalName.current

@Composable
fun Throws(): String = LocalName.current.ifEmpty { throw IllegalStateException() }

@Composable
fun Negate(): Int = -LocalShared.current

@Composable
fun NotFlag(flag: Boolean): Boolean = !flag && LocalShared.current > 0
