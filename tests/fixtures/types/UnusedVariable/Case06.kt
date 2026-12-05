package c6

class Test {
    private val used = "This is used"                
    fun use() {
        val unused = used
        println(used)
    }
}
