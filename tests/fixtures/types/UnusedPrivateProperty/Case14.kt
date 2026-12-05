package c14

object UnusedPrivateMemberPositiveObject {
    private const val unusedObjectConst = 2
    private val unusedField = 5
    private val clashingName = 5
    val useForClashingName = clashingName
    private val unusedObjectField = 4

    object Foo {
        private val unusedNestedVal = 1
    }
}
