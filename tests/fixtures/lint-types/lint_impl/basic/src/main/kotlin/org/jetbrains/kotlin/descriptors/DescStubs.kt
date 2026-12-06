package org.jetbrains.kotlin.descriptors
interface DeclarationDescriptor
interface ClassDescriptor : DeclarationDescriptor
enum class Modality { FINAL }
open class Visibility
object Visibilities { object Public : Visibility() }
object EffectiveVisibility { object Public }
