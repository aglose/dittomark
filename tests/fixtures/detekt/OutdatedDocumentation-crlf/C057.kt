interface Named {
    val name: String
}

/**
 * @property wrongName Wrong documentation
 */
class Person(
    override val name: String
) : Named
