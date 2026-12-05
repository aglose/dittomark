package c3

fun foo() {
    try {
        // ... some code
    } catch(exception: RuntimeException) {
        // some addition handling
        error(exception.stackTraceToString())
    }
}
