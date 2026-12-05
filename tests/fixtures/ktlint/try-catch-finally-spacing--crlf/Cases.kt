fun a() {
    try {
        foo()
    } catch (e: Exception) {
        bar()
    }
    finally {
        baz()
    }
    try { foo() } catch (e: Exception) {
    }
    try {
        foo() } finally {
        baz()
    }
}
