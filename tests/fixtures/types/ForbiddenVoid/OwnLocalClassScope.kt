package p.localmore

fun a() {
    class Void
    class Other {
        val x: Void? = null
    }
    val l = {
        val y: Void? = null
    }
    fun inner(v: Void?) {}
}

fun b(flag: Boolean) {
    if (flag) {
        class Void
    }
    val z: Void? = null
    when {
        flag -> {
            class Void
        }
        else -> {
            val w: Void? = null
        }
    }
}

val top = run {
    class Void
    val q: Void? = null
    q
}

class Holder {
    val p: Any = run {
        class Void
        val q: Void? = null
        1
    }
    val after: Void? = null
}
