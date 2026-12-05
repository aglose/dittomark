package fixtures

fun before() {
  val a = 1
}

// @formatter:off
fun inside() {
  val b = 2
      val c = 3
}
// @formatter:on

fun after() {
      val d = 4
}

class Holder {
    // @formatter:off
    fun inner() {
      val e = 5
    }
    // @formatter:on

    fun tail() {
      val f = 6
    }

    fun open() {
        // @formatter:off
      val g = 7
          val h = 8
    }

    fun later() {
      val i = 9
    }
}
