package cases

private val a = 3

class C {
    val prop: (Int) -> Unit = { _ -> Unit }
}

fun foo() {
    val _ = 1
}

fun backtick() {
    val `_` = 1
}

private val thisOneIsCool = 3

fun getResult(): Pair<String, String> = TODO()

fun function() {
    val (_, status) = getResult()
    val (x, y) = getResult()
}

class Impl : I {
    override val shortButOk = "banana"
}

interface I : I2 {
    override val shortButOk: String
}

interface I2 {
    @Suppress("VariableMinLength") val shortButOk: String
}

// Beyond the Spec.
val b = 1
val bb = 1
val `c` = 1
val é = 1
val éé = 1
val `😀` = 1
val `😀😀` = 1
val x1 = 1
val Int.e: Int get() = 1
const val K = 1
val longEnoughForFifteen = 1
val notLongEnough15 = 1
val exactlyFifteen_ = 1
val ééééééééééééééé = 1
val éééééééééééééé = 1
val `😀😀😀😀😀😀😀a` = 1
val `😀😀😀😀😀😀😀` = 1

interface Base {
    val i: Int
}

class Members : Base {
    override val i = 1
    val m = 1
    private var n = 1
    lateinit var o: String

    /** Documented. */
    @JvmField
    val p = 1

    @Suppress("VariableMinLength")
    val q = 1

    // A variable inside a property is never visited.
    val initialised = run {
        val r = 1
        r
    }
    val lazily by lazy {
        val s = 1
        s
    }
    val getter: Int
        get() {
            val t = 1
            return t
        }
    val literal = object {
        val u = 1
    }

    fun function(v: Int) {
        val w = 1
        val nested = run {
            val x = 1
            x
        }
        val (a, b) = run {
            val y = 1
            y to 2
        }
        run {
            val z = 1
        }
        when (val s = 1) {
            else -> Unit
        }
        for (i in listOf(1)) Unit
        listOf(1).forEach { e -> Unit }
        val obj = object {
            val o = 1
        }
    }

    fun returned() = object {
        val r = 1
    }

    companion object {
        val c = 1
        const val D = 1
    }
}

object Obj {
    val o = 1
}

enum class E {
    ENTRY {
        val e = 1
    };

    val f = 1
}
