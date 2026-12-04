package com.example.base

import androidx.navigation3.scene.Scene

abstract class OtherFileBase<T : Any> : Scene<T> {
    override fun equals(other: Any?): Boolean = true
    override fun hashCode(): Int = 1
}

open class SamePackageBase<T : Any> : OtherFileBase<T>()

class SamePackageDerived<T : Any> : SamePackageBase<T>()
