fun function (a: (input: String) -> Unit) {
    a.invoke("TEST")
}

fun test() {
    function({ input -> println(input) })
}
