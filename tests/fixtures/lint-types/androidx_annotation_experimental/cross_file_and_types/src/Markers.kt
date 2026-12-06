package com.example.expcross

import androidx.annotation.RequiresOptIn as AReq

@Retention(AnnotationRetention.BINARY)
@AReq(level = AReq.Level.ERROR)
annotation class CrossErr

@Retention(AnnotationRetention.BINARY)
@AReq(level = AReq.Level.WARNING, message = "Watch out for warning API")
annotation class CrossWarn

@CrossErr
interface ExpInterface

@CrossWarn
open class WarnClass {
    fun ping() {}
}
