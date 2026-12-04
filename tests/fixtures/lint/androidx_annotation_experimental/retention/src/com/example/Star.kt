package com.example.star

import kotlin.annotation.AnnotationRetention.*
import androidx.annotation.*

@kotlin.RequiresOptIn
@Retention(BINARY)
annotation class StarEntry

@kotlin.RequiresOptIn
@Retention(SOURCE)
annotation class StarSource

@RequiresOptIn
@Retention(BINARY)
annotation class StarImportedAndroidx
