package c20

fun bar() {
    foo { "one" }() { "two" }
}

fun foo(a: () -> String): (() -> String) -> Unit {
    return { }
}
