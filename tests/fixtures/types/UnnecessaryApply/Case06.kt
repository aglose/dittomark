package c6

class C {
    var prop = 0
}

fun main() {
    val list = ArrayList<C>()
    list.add(
        if (true) {
            C().apply {
                prop = 1
            }
        } else {
            C()
        }
    )
}
