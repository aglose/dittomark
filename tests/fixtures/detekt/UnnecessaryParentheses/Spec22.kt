fun test() {
    val (adjustedFromItem, fromFragment) =
        listOf(true to true)
            .firstOrNull { (from, frag) -> from && frag }
            ?: (null to null)
}
