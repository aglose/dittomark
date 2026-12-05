package c37

class A(val a: Int, val b: Int, val c: Int, val d: Int){
    inner class B {
        // this access
        inner class C(val a: Int = 0) {
            fun test(b: Int) {
                listOf(1).map { c ->  }
            }
        }
        init {
            listOf(1).map { d ->  }
        }
    }
}
