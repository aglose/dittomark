val a = """   
    text   
	
    $x   
    ${x}   
    last   
    """   
val b = """one line"""  
val c = """
    ${foo(   
        x)}
    ${   
        x   
    }   
    ${ /* comment   
    more */ x }
    ${ x // comment   
    }
    ${ listOf(1).map {   
        it   
    } }
    ${ """inner   
    raw""" }
    ${ "regular" +   
    "x" }
    """
val d = "regular ${foo(   
    x)} string"   
val e = "regular"   
val f = "regular   " +   
    "next"
val g = foo(   
    "string first on the next line")
val h = foo(   
    """raw first on the next line""")
val i = foo(  
    "s")
val j = 'c'   
val k = $$"""prefixed   
    $$x   
    """   
