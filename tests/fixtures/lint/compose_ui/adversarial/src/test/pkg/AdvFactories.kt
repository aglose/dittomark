package test.pkg

import androidx.compose.ui.Modifier

fun plain(): Modifier = Modifier
fun Modifier.ok(): Modifier = this
fun Modifier.Companion.companion(): Modifier = Modifier
fun <T> T.generic(): Modifier = Modifier
fun <T : Modifier> T.bounded(): Modifier = this
fun Modifier?.nullable(): Modifier = Modifier
fun (() -> Unit).fnReceiver(): Modifier = Modifier
fun Int.wrong(): Modifier = Modifier
fun `backtick`(): Modifier = Modifier
fun withNullable(): Modifier? = null
fun parenthesized(): (Modifier) = Modifier
fun qualified(): androidx.compose.ui.Modifier = Modifier
abstract class Holder {
    abstract fun abstractFactory(): Modifier
    open fun member(): Modifier = Modifier
    val prop: Modifier get() = Modifier
    companion object {
        fun inCompanion(): Modifier = Modifier
    }
}
object Obj {
    fun inObject(): Modifier = Modifier
    @JvmStatic fun static(): Modifier = Modifier
}
val topLevel: Modifier get() = Modifier
val Int.extProp: Modifier get() = Modifier
val Modifier.okProp: Modifier get() = this
val topNoGetter: Modifier = Modifier
var topVar: Modifier
    get() = Modifier
    set(value) {}
private val privateProp: Modifier get() = Modifier
val annotated: Modifier @Suppress("x") get() = Modifier
inline fun inlined(): Modifier = Modifier
fun expect(): Modifier
enum class E {
    A {
        override fun f(): Modifier = Modifier
    };
    abstract fun f(): Modifier
}
fun local() {
    fun localFactory(): Modifier = Modifier
    val lambda = fun(): Modifier = Modifier
}
