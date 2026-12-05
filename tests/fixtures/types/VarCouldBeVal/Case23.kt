package c23

fun test() {
    val wrapper = object {
        var test: Boolean = true
    }
    wrapper.test = false
}
