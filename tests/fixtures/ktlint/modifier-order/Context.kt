package cases

context(String)
private fun withContext() {}

private context(String) fun ctx2() {}

@Suppress("ktlint:standard:modifier-order")
protected open fun suppressed() {}
