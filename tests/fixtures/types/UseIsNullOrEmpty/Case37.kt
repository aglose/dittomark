package c37

class Test {
    var x: List<Int>? = null

    fun test() {
        if (x == null || x?.count() == 0) return
    }
}
