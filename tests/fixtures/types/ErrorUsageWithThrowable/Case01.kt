package c1

fun foo() {
    try {
        // ... some code
    } catch(err: RuntimeException) {
        // some addition handling
        error(err)
    }
}
