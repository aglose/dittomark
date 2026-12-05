package fixture

@B(2) fun bOnly() {}

@Suppress("x") fun suppressOnly() {}

@SUPPRESS("x") fun upper() {}

annotation class SUPPRESS(val v: String)
