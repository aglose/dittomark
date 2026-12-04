class Cases {
    val a = String::class
    val b = String ::class
    val c = String:: class
    val d = String :: class
    val e = String::length
    val f = String ::length
    val g = String:: length
    val h = String :: length
    val i = ::println
    val j = listOf(1).map(::println)
    val k = listOf(1).map( ::println)
    val l = listOf(1).map(  ::println)
    val m = listOf(1).map(	::println)
    val n = this::a
    val o = this ::a
    val q = String::
        length
    val r = String /* c */::length
    val s = String::/* c */length
    val t = "a :: b"
    val u = String?::length
    val v = List<String> ::size
    val w = String::class.java
    val x = String ::class.java
    val y = run {  ::println }
    fun z() = super::toString
}
