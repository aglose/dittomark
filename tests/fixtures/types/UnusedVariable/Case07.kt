package c7

class Test {
  private val foo = "member"

  fun usingMember() {
      val foo = "non-member" // not used
      println(this.foo)
  }

  fun usingLocal() {
        val foo = "non-member" // used
        println(foo)
  }
}
