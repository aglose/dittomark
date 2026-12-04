/**
 * @property id The identifier
 */
abstract class Entity(open val id: String)

/**
 * @property name The user name
 * @property email The user email
 */
class User(
    override val id: String,
    val name: String,
    val email: String
) : Entity(id)
