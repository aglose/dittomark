package com.example.experimental

import androidx.annotation.RequiresOptIn as AndroidxRequiresOptIn

@Retention(AnnotationRetention.BINARY)
@AndroidxRequiresOptIn(level = AndroidxRequiresOptIn.Level.ERROR)
annotation class ErrorMarker

class Holder {
    @ErrorMarker
    private val priv: Int = 1

    @ErrorMarker
    @JvmField
    val jf: Int = 2

    @ErrorMarker
    var plain: Int = 3

    @ErrorMarker
    lateinit var late: String

    fun use(): Int {
        late = "x"
        plain = 4
        return priv + jf + plain + this.priv
    }
}

@ErrorMarker
val topProp = 5

@ErrorMarker
const val TOP_CONST = 6

fun other(h: Holder): Int = h.jf + h.plain + topProp + TOP_CONST
