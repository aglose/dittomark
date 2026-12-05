package cases

fun f1() {
    val a = 1;
    /* @formatter:off standard:no-semi */
    val b = 1;
    /* @formatter:on standard:no-semi */
    val c = 1;
    // @formatter:off standard:max-line-length
    val d = 1;
    // @formatter:on standard:max-line-length
    val e = 1;
}

class C {
    val x = 1;

    // @formatter:off

    val y = 1;
    fun z() = 1;
}

fun f2() = run {
    val a = 1;
    // @formatter:off
    val b = 1;
    val c = 1;
}

fun f3() {
    when (1) {
        1 -> {
            val a = 1;
        }
        // @formatter:off
        else -> {
            val b = 1;
        }
    }
    val c = 1;
}

fun f4() {
    // @formatter:off
    // @formatter:off
    val a = 1;
    // @formatter:on
    val b = 1;
    // @formatter:on
    val c = 1;
    /*   @formatter:off   */
    val d = 1;
    /* @formatter:on*/
    val e = 1;
}

val g = 1; // @formatter:off
val h = 1;
