package c25

class Class {
    private val commonVal: Int = 0
    inner class LocalClass1 {
        private val commonVal: Int = 0
        inner class LocalClass2 {
            private val commonVal: Int = 0
            fun test() = println(this@LocalClass1.commonVal)
        }
    }
}
