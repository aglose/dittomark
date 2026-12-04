package cases

class Box {
    fun a() {}
    fun b(): Box = this
    val p: Box? = null
}

/** KDoc on a function whose body is only an also. */
fun kdoc(box: Box) = box.also {
    /** a free doc comment */
    it.a()
}

class Holder(val box: Box) {
    init {
        box.also { it.a(); it.b() }
    }

    val prop: Box
        get() = box.also { it.a() }

    fun local() {
        fun inner() = box.also { it?.a() }
        val anon = object {
            val q = box.also { it.p }
        }
        val l = { box.also { it.a() } }
        inner()
    }

    companion object {
        fun c(box: Box) = box.also { it.b().a() }
    }
}

enum class E(val box: Box) {
    A(Box().also { it.a() }),
    B(Box()) {
        override fun f() = box.also { it.a() }
    };

    open fun f(): Box = box
}

fun defaults(box: Box, x: Box = Box().also { it.a() }) {}

fun templates(box: Box) = "${box.also { it.a() }}"

fun generic(box: Box) {
    box.also<Box> { it.a() }
    box.`also` { it.a() }
    box.also label@{ it.a() }
    box.also @Ann { it.a() }
    box.also(block = { it.a() })
    box.also({ it.a() })
    box.also(({ it.a() }))
    box.also { `it`.a() }
    box.also { it.p!!.a() }
    box.also { it!!.a() }
    box.also { (it).a() }
    box.also { it.a(); }
    box.also { ; }
    box.also { it }
    box.also { it.a() }.also { it.a() }.also { this.a() }
    box.also {
        it.a()
        // trailing
    }
    box.also {
        if (true) it.a()
    }
    box.also { it::a.invoke() }
    box.also { it[0] }
    box.also { it.a()
        it.b() }
    box?.also { it?.a() }
    box.also { x -> x.a() }
    box.also { it -> it.a() }
    with(box) { also { it.a() } }
}

annotation class Ann

fun suppressed(box: Box) {
    @Suppress("AlsoCouldBeApply")
    val a = box.also { it.a() }
    val b = @Suppress("AlsoCouldBeApply") box.also { it.a() }
    box.also @Suppress("AlsoCouldBeApply") { it.a() }
    val é = "😀"; box.also { it.a() }
}
