interface Base {
    val property: Int
}

object Derived : Base {
    override val property = 1
}
