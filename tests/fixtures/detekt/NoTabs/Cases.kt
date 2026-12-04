package cases

class NoTabs {
	fun indented() {
		println("A message")
	}

    val s = "a	b"
    val t = """a	b
	c"""
    val u = "${	1	+	2	}"
    val v = """${
	1
    }"""
    val c = '	'
    val x = 1	// trailing comment
    val y = 2 //	tab in comment
    /*	tab in block comment
	*/
    val z =	3
    val w	=	4;	val w2 = 5
    fun f(	a: Int,	b: Int	) = a	+	b
}	
	
	// comment after a tab on its own line
		
