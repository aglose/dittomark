package androidx.compose.ui

interface Modifier {
    fun then(other: Modifier): Modifier = this

    companion object : Modifier
}
