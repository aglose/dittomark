package c66

class Impl : MutableMap<String, Int> by HashMap() {
    fun f() {
        put("a", 1)
        this.put("a", 1)
        get("a")
        this.get("a")
    }
}

class MyMap : HashMap<String, Int>() {
    fun f() {
        this.get("a")
        this.put("a", 1)
        super.get("a")
        super.put("a", 1)
    }
}

fun f(i: Impl, m: MyMap) {
    i.put("a", 1)
    i.get("a")
    m.put("a", 1)
    m.get("a")
}
