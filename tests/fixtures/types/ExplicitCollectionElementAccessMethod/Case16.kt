package c16

fun doSomething(action: () -> Unit) {
    action()
}

fun main() {
    val map = mutableMapOf<Int, String>()
    doSomething { 
        map.put(123, "abc") 
        map.put(456, "def") 
        map.put(789, "ghi") 
    }
}
