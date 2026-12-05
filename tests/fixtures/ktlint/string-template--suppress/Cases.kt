fun f(foo: String) {
    val a = "${foo}"
    @Suppress("ktlint:standard:string-template")
    val b = "${foo}"
    @Suppress("RemoveCurlyBracesFromTemplate")
    val c = "${foo}"
    @Suppress("ktlint:standard:string-template")
    val d = "${foo.toString()}"
}
