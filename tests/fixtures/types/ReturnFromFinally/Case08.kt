package c8

fun expression() = try {
    "try"
} catch (e: Exception) {
    "exception"
} finally {
    compute()
}

fun compute(): String = "value"
