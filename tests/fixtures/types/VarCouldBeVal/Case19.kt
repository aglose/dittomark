package c19

fun createObject() = object {
    private var myVar: String? = null
    fun assign(value: String?) {
        var myVar = value
    }
}
