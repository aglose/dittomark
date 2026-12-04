package com.example

import androidx.compose.runtime.Composable

interface PropBase {
    @get:Composable
    val overridden: Unit

    val overridden2: Unit
        @Composable get

    @get:Composable
    val AbstractInt: Int

    val fine: Int
        @Composable get
}

class PropImpl : PropBase {
    @get:Composable
    override val overridden: Unit
        get() = Unit

    override val overridden2: Unit
        @Composable get() = Unit

    @get:Composable
    override val AbstractInt: Int = 1

    override val fine: Int
        @Composable get() = 1

    val member: Unit
        @Composable get() = Unit

    @get:Composable
    val MemberDefaultInt: Int = 1

    @get:Composable
    private val PrivateMemberDefaultInt: Int = 1

    @get:Composable
    protected val ProtectedDefaultInt: Int = 1

    @get:Composable
    @JvmField
    val JvmFieldInt: Int = 1

    @get:Composable
    @kotlin.jvm.JvmField
    val FqJvmFieldInt: Int = 1

    companion object {
        val inCompanion: Unit
            @Composable get() = Unit

        // A @JvmStatic member of a companion is two methods: reported twice.
        @JvmStatic
        val staticProp: Unit
            @Composable get() = Unit

        @get:JvmStatic
        val staticGetProp: Unit
            @Composable get() = Unit

        val jvmStaticOnGetter: Unit
            @JvmStatic @Composable get() = Unit

        @JvmStatic
        @get:Composable
        val StaticDefaultInt: Int = 1

        @JvmStatic
        val staticNotComposable: Unit
            get() = Unit
    }
}

object Single {
    @JvmStatic
    val objectStaticProp: Unit
        @Composable get() = Unit

    val objectProp: Unit
        @Composable get() = Unit
}

private class PrivateClass {
    @get:Composable
    val InPrivateClassInt: Int = 1
}

abstract class AbstractProps {
    @get:Composable
    abstract val abstractUnit: Unit

    @get:Composable
    abstract val AbstractUpperInt: Int

    @get:Composable
    open val OpenInt: Int = 1
}

fun local() {
    val o = object {
        val inObjectLiteral: Unit
            @Composable get() = Unit
    }
}
