package c18

class Test {
    fun bar(a: Int) {
        foo { _ -> 
            val (c, _) = 1 to 2
        }        
    }

    fun foo(b: (Int) -> Unit) {
         return b(0)   
    }
}
