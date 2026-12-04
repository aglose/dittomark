package c35

class A(val a: Int, val b: Int, val c: Int, val d: Int){
    inner class B(val a: Int = 0) {
        fun test(b: Int) {
            // this access
            listOf(1).map { c ->  }
        }
        init {
            listOf(1).map { d ->  }
        }
    }
}
