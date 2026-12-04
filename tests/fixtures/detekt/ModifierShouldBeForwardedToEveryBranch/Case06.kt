// does not mistake a shadowing slot for a same named declaration

package androidx.compose.ui
interface Modifier {
    fun then(other: Modifier): Modifier = this
    companion object : Modifier
}
