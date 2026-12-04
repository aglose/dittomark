package adv

fun w2() {
    try {} catch (e: Exception) {
        val m = e.message
        run {
            val m = 2
            throw IllegalStateException(m)
        }
    }
    try {} catch (e: Exception) {
        run {
            val x = 1
            throw IllegalStateException(m)
        }
        val m = e.message
    }
    try {} catch (e: Exception) {
        run {
            val m = 1
        }
        val m = e.message
        throw IllegalStateException(m)
    }
    try {} catch (e: Exception) {
        val m = e.message
        throw IllegalStateException(m, run { val m = e; m })
    }
    try {} catch (e: Exception) {
        throw IllegalStateException(run { val m = e; m }, run { val m = e.message; m })
    }
    try {} catch (e: Exception) {
        throw IllegalStateException(run { val q = 1; q }, run { val q = e.message; q })
    }
    try {} catch (e: Exception) {
        throw IllegalStateException(run { val q = e.message; q }, run { val q = 1; q })
    }
    try {} catch (e: Exception) {
        throw IllegalStateException(run { val q = e.message; q }, run { val q = e; q })
    }
    val q = 5
    try {} catch (e: Exception) {
        throw IllegalStateException(q)
    }
    try {
    } catch (e: Exception) {
        fun local() { val m = e.message }
        throw IllegalStateException(m)
    }
    try {} catch (e: Exception) {
        throw IllegalStateException(e.message, null)
    }
}
val qq = 1
fun w3() {
    val m = 1
    try {} catch (e: Exception) {
        if (true) {
            throw IllegalStateException(m)
        }
        val m = e.message
    }
}
