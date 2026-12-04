/**
 * Comment
 * [prop1] - non-public property
 * [prop2] - public property
 */
class Test(
    private val nonReferencedProp: Int = 0,
    private val prop1: Int = 0,
    val prop2: Int = 0,
)
