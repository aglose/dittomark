package c20

class C {
    val prop = 5
}

fun f() {
    C().apply {
        prop
    }

    C().apply {
        this.prop
    }
}
