package c20

fun createObject() = object {
    private var myVar: String? = null
    fun assign(value: String?) {
        this.myVar = value
    }
}
