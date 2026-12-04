open class HasId(open val id: Long)

/**
 * @property name The name
 */
data class Item(
    override val id: Long,
    val name: String
) : HasId(id)
