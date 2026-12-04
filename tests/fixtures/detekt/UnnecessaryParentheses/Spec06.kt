fun function (integer: Int, a: (input: String) -> Unit) {
    a.invoke("TEST")
}

fun test() {
    function(1, { input -> println(input) })
}
