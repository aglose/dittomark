package p

fun Modifier.a(): Modifier = composed { this }
fun Modifier.b(): Modifier { return@b composed { this } }
fun Modifier.c(): Modifier { return (composed { this }) }
fun Modifier.d(): Modifier = this.composed { this }
fun Modifier?.e(): Modifier = composed { this }
fun @Ann Modifier.f(): Modifier = composed { this }
fun Modifier.g(): Modifier { if (x) return composed { this }; return this }
fun Modifier.h(): Modifier {
    // comment
    return composed { this }
    return composed { that }
}
fun GlanceModifier.i(): GlanceModifier = composed { this }
fun <T> Modifier.j(): Modifier = composed<T> { this }
fun Modifier.k(): Modifier = composed(inspectorInfo = {}) { this }
fun Modifier.l(): Modifier = (composed { this })
fun Modifier.m(): Modifier = `composed` { this }
@Composable
fun Modifier.n(): Modifier = composed { this }
class X {
    /** doc */
    fun Modifier.o(): Modifier = composed { this }
    val p = fun Modifier.(): Modifier = composed { this }
    val q get() = fun Modifier.() { return composed { this } }
}
fun Modifier.r() = composed { this }
fun Modifier.s(): Modifier = androidx.compose.ui.composed { this }
fun Modifier .t(): Modifier = composed { this }
fun Modifier.u() { return }
