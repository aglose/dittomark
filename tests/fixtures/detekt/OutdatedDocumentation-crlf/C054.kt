/**
 * @property name The name
 */
open class Named(open val name: String)

/**
 * @property age The age
 */
class Person(
    override val name: String,
    val age: Int
) : Named(name)
