package com.example

import androidx.annotation.RequiresOptIn

@Retention(AnnotationRetention.BINARY)
@RequiresOptIn(level = RequiresOptIn.Level.ERROR)
annotation class UnstableApi

@Retention(AnnotationRetention.BINARY)
@RequiresOptIn(level = RequiresOptIn.Level.ERROR)
annotation class OtherApi

class Player {
    @UnstableApi
    fun seekToDefault() {}

    @OtherApi
    fun other() {}
}

fun use(p: Player) {
    p.seekToDefault()   // opted in project-wide through lint.xml
    p.other()           // not opted in
}
