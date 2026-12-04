@file:Suppress("ForbiddenSuppress", "detekt:all", "all")

package config

@Suppress("ARule")
class InSuppressedFile {
    @Suppress("BRule", "ARule")
    fun f() = Unit
}
