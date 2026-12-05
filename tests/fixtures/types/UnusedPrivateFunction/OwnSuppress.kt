package own.suppress

class Suppressed {
    @Suppress("unused")
    private fun byAlias() = 1

    @Suppress("UNUSED")
    private fun byOtherCase() = 1

    @Suppress("detekt:UnusedPrivateFunction")
    private fun byQualified() = 1

    @Suppress("UnusedPrivateMember")
    private fun byOldName() = 1
}

@Suppress("unused")
class SuppressedClass {
    private fun inside() = 1
}
