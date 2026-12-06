package com.example.navcross

import androidx.annotation.Keep
import kotlinx.serialization.Serializable

class CrossMissingSer(val name: String)

enum class CrossUnkeptEnum { FIRST, SECOND }

@Keep
enum class CrossKeptEnum { ONLY }

@Serializable
data class CrossRouteWithEnum(
    val unkept: CrossUnkeptEnum,
    val kept: CrossKeptEnum
)

@Serializable
class CrossRouteWithCompanion {
    companion object
}

@Serializable
object CrossOkObject
