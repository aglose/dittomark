package fixture

fun guards(x: Int, y: Any) {
    when (y) {
        is String if
            x == 1 -> {}
        is Int if x == 2 -> {}
        1,
        2 -> {}
        else -> {}
    }
}
