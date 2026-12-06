package com.example.expcross

import androidx.annotation.OptIn as AOptIn

class ImplExp : ExpInterface

fun takesWarn(w: WarnClass): WarnClass? {
    w.ping()
    return w
}

val topProp: WarnClass? = null

@AOptIn(CrossErr::class)
class OptedInImpl : ExpInterface

@AOptIn(markerClass = [CrossWarn::class])
fun optedInWarn(w: WarnClass) {
    w.ping()
}
