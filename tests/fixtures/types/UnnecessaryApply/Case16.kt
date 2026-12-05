package c16

class C(var prop: Int) {
    private val c by lazy {
        C(1).apply { prop = 3 }
    }
}
