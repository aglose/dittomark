package com.example

import kotlin.annotation.AnnotationRetention.SOURCE
import androidx.annotation.experimental.Experimental

@RequiresOptIn
annotation class DefaultRetention

@RequiresOptIn
@Retention(AnnotationRetention.BINARY)
annotation class BinaryRetention

@RequiresOptIn(level = RequiresOptIn.Level.WARNING)
@Retention(AnnotationRetention.RUNTIME)
annotation class ExplicitRuntime

@Retention(AnnotationRetention.SOURCE)
@RequiresOptIn(message = "x")
annotation class SourceRetention

@kotlin.RequiresOptIn
@kotlin.annotation.Retention(kotlin.annotation.AnnotationRetention.BINARY)
annotation class FullyQualified

@kotlin.RequiresOptIn
@kotlin.annotation.Retention(kotlin.annotation.AnnotationRetention.SOURCE)
annotation class FullyQualifiedSource

@RequiresOptIn
@Retention(SOURCE)
annotation class ImportedEntry

@RequiresOptIn
@Retention(value = AnnotationRetention.BINARY)
annotation class NamedArgument


@RequiresOptIn
@java.lang.annotation.Retention(java.lang.annotation.RetentionPolicy.CLASS)
annotation class JavaRetention

@Experimental
annotation class AndroidxExperimental

@Experimental
@Retention(AnnotationRetention.BINARY)
annotation class AndroidxExperimentalBinary

@androidx.annotation.RequiresOptIn
annotation class AndroidxRequiresOptIn

@androidx.annotation.RequiresOptIn
@Retention(AnnotationRetention.BINARY)
annotation class AndroidxRequiresOptInBinary

@kotlin.Experimental
annotation class KotlinExperimental

@RequiresOptIn
class NotAnAnnotation

object Outer {
    @RequiresOptIn
    @Retention(AnnotationRetention.SOURCE)
    annotation class Nested
}

@Suppress("ExperimentalAnnotationRetention")
@RequiresOptIn
annotation class Suppressed

@RequiresOptIn
@Retention(AnnotationRetention.UNKNOWN)
annotation class UnknownEntry

@RequiresOptIn
@Retention
annotation class NoArgument

@RequiresOptIn
@Experimental
annotation class Twice

@Retention(AnnotationRetention.BINARY)
annotation class NotAMarker

@RequiresOptIn
@androidx.annotation.RequiresOptIn
annotation class TwoMarkers

@RequiresOptIn
fun notAClass() {}

@RequiresOptIn
@Retention(AnnotationRetention.BINARY)
@Retention(AnnotationRetention.SOURCE)
annotation class TwoRetentions

@RequiresOptIn @Retention(AnnotationRetention.BINARY) annotation class OneLine

@RequiresOptIn
@Retention(AnnotationRetention . SOURCE)
annotation class `Back Ticked`

@RequiresOptIn
@Retention(kotlin.annotation.AnnotationRetention.BINARY)
annotation class PartlyQualified

@RequiresOptIn
@kotlin.annotation.Retention(AnnotationRetention.SOURCE)
annotation class QualifiedRetentionOnly
