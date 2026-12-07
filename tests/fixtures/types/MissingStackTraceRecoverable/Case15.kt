package c15
class ComputedPropException : Exception() {
    val computed: Int get() = 1
    companion object { val staticProp = 2 }
}
