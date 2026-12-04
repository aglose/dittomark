class Test {
    val items = Item.values().map { it.text }.toList()
}

private enum class Item(val text: String) {
    A("A"),
    B("B"),
    C("C")
}
