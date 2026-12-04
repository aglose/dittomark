// Issue 14: in a block, `object :` and `object {` are object literals, modifiers or not.
fun f() {
    @Ann object : Foo {}
    companion object {}
    object Named {}
}
