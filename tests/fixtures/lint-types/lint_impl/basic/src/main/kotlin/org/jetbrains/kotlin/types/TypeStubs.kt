package org.jetbrains.kotlin.types
interface KotlinType { fun isMarkedNullable(): Boolean = false }
object TypeUtils { fun getType(): KotlinType = TODO() }
