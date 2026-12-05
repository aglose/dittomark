package c21

fun createObject() = object {
    private var myVar: String? = null
    fun assign(value: String?) {
        var myVar = value
        this.myVar = value
    }
}
