package demo.more

class Visits {
    fun comments(x: Int) {
        val a = 1 /* block
        comment */ val b = 2
        foo(/** doc */ x)
        if (x > 1) /** in then */ foo(a + b)
        val l = { /* c */ foo(x) }
        val m = { y: Int -> /** doc after arrow */ y }
        try{
            foo(1)
        } catch(e: Exception) {
        } finally{
        }
    }

    var prop: Int = 0
        get () = field
        set (value) { field = value }

    fun indent() {
          foo(1)
      foo(2)
        val s = """
            text
              """.trimIndent()
    }

    val t: suspend() -> Unit = {}
    fun foo(x: Int) = x
    // comment
    fun bar() = Unit
}
