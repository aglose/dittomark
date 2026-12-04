package com.example

import androidx.compose.runtime.Composable

interface Named {
    @get:Composable
    val Overridden: Int
}

// The getter of a constructor property is generated: named as the property.
class Props(
    @get:Composable val UpperInt: Int,
    @get:Composable val lowerInt: Int,
    @get:Composable val lowerUnit: Unit,
    @get:Composable val UpperUnit: Unit,
    @get:Composable val nullableUnit: Unit?,
    @get:Composable var MutableInt: Int,
    @get:Composable internal val InternalInt: Int,
    @get:Composable protected val ProtectedInt: Int,
    @get:Composable @get:JvmName("renamed") val RenamedInt: Int,
    @get:[Composable JvmName("x")] val ListedInt: Int,
    @get:Composable vararg val VarargInts: Int,
    // No getter, or not this one's to name.
    @get:Composable private val PrivateInt: Int,
    @get:Composable override val Overridden: Int,
    @get:Composable @JvmField val JvmFieldInt: Int,
    // Not a property, not the getter, not composable.
    @get:Composable PlainParameter: Int,
    @param:Composable val ParamTarget: Int,
    @get:JvmName("y") val OnlyRenamed: Int,
    val Plain: Int,
) : Named

data class DataProps(@get:Composable val DataInt: Int, @get:Composable val dataUnit: Unit)

@JvmInline
value class ValueProps(@get:Composable val ValueInt: Int)

enum class EnumProps(@get:Composable val EnumInt: Int) { A(1) }

class WithKeyword internal constructor(@get:Composable val KeywordInt: Int)

class Secondary {
    constructor(@get:Composable NotAProperty: Int)
}

fun function(@get:Composable NotAProperty: Int) {}
