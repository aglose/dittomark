package c18

fun test() {
    var shadowed = 1
    fun nestedFunction() {
        var shadowed = 2
        shadowed = 3
    }
}
