package c4

private var a = 1

fun foo() {
    with(UnknownReference) {
        a = 2
    }
}
