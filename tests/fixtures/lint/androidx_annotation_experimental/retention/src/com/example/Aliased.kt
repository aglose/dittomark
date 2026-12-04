package com.example

import kotlin.RequiresOptIn as Roi
import kotlin.annotation.Retention as Keep

@Roi
annotation class Aliased

@Roi
@Keep(AnnotationRetention.BINARY)
annotation class AliasedBinary

@RequiresOptIn
annotation class HiddenByAlias

@Roi
@Retention(AnnotationRetention.BINARY)
annotation class RetentionHiddenByAlias
